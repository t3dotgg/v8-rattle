//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{LocalUnchecked_Message, LocalUnchecked_Module};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::copy_backward::__copy_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result_const_i8_ptr_i8_ptr, __in_out_result_const_string_ptr_string_ptr,
    __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{__rewrap_iter_usize_ptr_52c7, __unwrap_iter_usize_ptr_4586};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398, __rewrap_range_const_i8_ptr_3250,
};
use crate::lib::__bit_reference::__bit_iterator___bitset_2_128_0;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__memory::shared_ptr::shared_ptr_StackFrame;
use crate::lib::__utility::pair::{pair_i32_i32, pair_usize_usize};
use crate::lib::regex::{__state_i8, csub_match};
use crate::lib::string::string;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::vector::Vector_const_u8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{UseInterval, UsePosition};
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Object};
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
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114, __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2,
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485, __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646,
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68, __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b,
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd, __Cr___in_out_result_Value_ptr_Value_ptr_1dce8,
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a, __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530,
    __in_out_result_001b, __in_out_result_0264, __in_out_result_026b, __in_out_result_02b8, __in_out_result_0344,
    __in_out_result_0387, __in_out_result_059a, __in_out_result_05c8, __in_out_result_0651, __in_out_result_06da,
    __in_out_result_0737, __in_out_result_08ad, __in_out_result_0927, __in_out_result_09f4, __in_out_result_0aba,
    __in_out_result_0abd, __in_out_result_0c40, __in_out_result_0ea0, __in_out_result_16f0, __in_out_result_1bf5,
    __in_out_result_1e5b, __in_out_result_215e, __in_out_result_217f, __in_out_result_2319, __in_out_result_23f2,
    __in_out_result_25de, __in_out_result_267c, __in_out_result_2730, __in_out_result_2832, __in_out_result_2899,
    __in_out_result_29bb, __in_out_result_2a09, __in_out_result_2b4f, __in_out_result_2e7b, __in_out_result_2e9b,
    __in_out_result_2efa, __in_out_result_3610, __in_out_result_3625, __in_out_result_391a, __in_out_result_3a21,
    __in_out_result_3c26, __in_out_result_3ef7, __in_out_result_3ffb, __in_out_result_40ad, __in_out_result_4111,
    __in_out_result_4353, __in_out_result_4368, __in_out_result_4490, __in_out_result_46bb, __in_out_result_47f6,
    __in_out_result_4858, __in_out_result_4952, __in_out_result_4c46, __in_out_result_4ed0, __in_out_result_4fa3,
    __in_out_result_4fb4, __in_out_result_535d, __in_out_result_5414, __in_out_result_542a, __in_out_result_5596,
    __in_out_result_59cd, __in_out_result_5f1b, __in_out_result_6091, __in_out_result_62d3, __in_out_result_6390,
    __in_out_result_644b, __in_out_result_654a, __in_out_result_67e9, __in_out_result_67ed, __in_out_result_683b,
    __in_out_result_68b3, __in_out_result_6aa4, __in_out_result_6eed, __in_out_result_7040, __in_out_result_76ca,
    __in_out_result_7934, __in_out_result_7cd5, __in_out_result_7d22, __in_out_result_7f9c, __in_out_result_80c2,
    __in_out_result_82af, __in_out_result_84bb, __in_out_result_84d3, __in_out_result_85a9, __in_out_result_87c7,
    __in_out_result_899c, __in_out_result_8b59, __in_out_result_8b7a, __in_out_result_8c2d, __in_out_result_8d39,
    __in_out_result_8d5c, __in_out_result_8d70, __in_out_result_9038, __in_out_result_929c, __in_out_result_9387,
    __in_out_result_947e, __in_out_result_94b5, __in_out_result_96a3, __in_out_result_96be, __in_out_result_96db,
    __in_out_result_9723, __in_out_result_982e, __in_out_result_9906, __in_out_result_99ce, __in_out_result_9b12,
    __in_out_result_9e08, __in_out_result_BasePage_ptr_ptr_b9d9, __in_out_result_CallTarget_ptr_CallTarget_ptr,
    __in_out_result_CaseInfo_ptr_2337, __in_out_result_CaseInfo_ptr_CaseInfo_ptr, __in_out_result_Case_ptr_Case_ptr,
    __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr, __in_out_result_EntryInfo_ptr_EntryInfo_ptr,
    __in_out_result_Flag_ptr_Flag_ptr, __in_out_result_FrameSummary_ptr_993d, __in_out_result_HeapBase_ptr_ptr_096a,
    __in_out_result_Interval_ptr_Interval_ptr, __in_out_result_Job_ptr_ptr_Job_ptr_ptr,
    __in_out_result_MemoryRange_ptr_b1f4, __in_out_result_Node_ptr_ptr_ptr_9dcd,
    __in_out_result_OpIndex_ptr_OpIndex_ptr, __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr,
    __in_out_result_PooledPage_ptr_PooledPage_ptr, __in_out_result_PreFinalizer_ptr_92f9,
    __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr, __in_out_result_String16_ptr_String16_ptr,
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr, __in_out_result_UseInterval_ptr_UseInterval_ptr,
    __in_out_result_V_Object_ptr_OpIndex_ptr, __in_out_result_ValueType_ptr_ValueType_ptr,
    __in_out_result_WasmCode_ptr_ptr_36d3, __in_out_result_WasmExport_ptr_33b2,
    __in_out_result_WasmExport_ptr_WasmExport_ptr, __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr,
    __in_out_result___wrap_iter_const_u8_ptr_u8_ptr, __in_out_result___wrap_iter_u8_ptr_u8_ptr, __in_out_result_a148,
    __in_out_result_a235, __in_out_result_a4b9, __in_out_result_a516, __in_out_result_a6b9, __in_out_result_a75f,
    __in_out_result_aa10, __in_out_result_ab66, __in_out_result_b60e, __in_out_result_b64d, __in_out_result_b88b,
    __in_out_result_bb94, __in_out_result_bbb5, __in_out_result_bc5e, __in_out_result_be2c, __in_out_result_bf79,
    __in_out_result_c155, __in_out_result_c35e, __in_out_result_c403, __in_out_result_c4be, __in_out_result_ca00,
    __in_out_result_cb32, __in_out_result_cb6d, __in_out_result_cb83, __in_out_result_cc7f,
    __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr, __in_out_result_const_Interval_ptr_Interval_ptr,
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr, __in_out_result_const_Sample_ptr_Sample_ptr,
    __in_out_result_const_Type_ptr_Type_ptr, __in_out_result_const_f32_ptr_f32_ptr,
    __in_out_result_const_f64_ptr_f64_ptr, __in_out_result_const_fn_ptr_fn_ptr, __in_out_result_const_i32_ptr_i32_ptr,
    __in_out_result_const_i8_ptr_88eb, __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr,
    __in_out_result_const_u16_ptr_u8_ptr, __in_out_result_const_u32_ptr_u32_ptr,
    __in_out_result_const_u8_ptr___wrap_iter_u8_ptr, __in_out_result_const_u8_ptr_u16_ptr,
    __in_out_result_const_u8_ptr_u8_ptr, __in_out_result_const_usize_ptr_usize_ptr, __in_out_result_d0bc,
    __in_out_result_d0de, __in_out_result_d17a, __in_out_result_d2dd, __in_out_result_d2f4, __in_out_result_d65c,
    __in_out_result_d6b9, __in_out_result_d72d, __in_out_result_d763, __in_out_result_d8d4, __in_out_result_dcc9,
    __in_out_result_dea6, __in_out_result_deec, __in_out_result_dfde, __in_out_result_e004, __in_out_result_e21d,
    __in_out_result_e258, __in_out_result_e3ab, __in_out_result_e4d9, __in_out_result_e60d, __in_out_result_e962,
    __in_out_result_e9af, __in_out_result_e9ea, __in_out_result_eae9, __in_out_result_ebd2, __in_out_result_ef91,
    __in_out_result_efff, __in_out_result_f256, __in_out_result_f299, __in_out_result_f29c,
    __in_out_result_f32_ptr_f32_ptr, __in_out_result_f4e4, __in_out_result_f59a, __in_out_result_f5a7,
    __in_out_result_f64_ptr_f64_ptr, __in_out_result_f698, __in_out_result_f707, __in_out_result_f82d,
    __in_out_result_f830, __in_out_result_f99d, __in_out_result_f9b0, __in_out_result_fb10, __in_out_result_fc06,
    __in_out_result_fcc5, __in_out_result_fn_ptr_fn_ptr, __in_out_result_i32_ptr_i32_ptr,
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr, __in_out_result_u16_ptr_u16_ptr, __in_out_result_u32_ptr_u32_ptr,
    __in_out_result_u8_ptr_u8_ptr, __in_out_result_usize_ptr_ptr_usize_ptr_ptr, __in_out_result_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_0275, __rewrap_iter_0334, __rewrap_iter_03cb, __rewrap_iter_062a, __rewrap_iter_065f,
    __rewrap_iter_0862, __rewrap_iter_0a74, __rewrap_iter_0b03, __rewrap_iter_0f82, __rewrap_iter_15bf,
    __rewrap_iter_15cd, __rewrap_iter_1728, __rewrap_iter_180c, __rewrap_iter_1829, __rewrap_iter_1e9b,
    __rewrap_iter_2286, __rewrap_iter_2481, __rewrap_iter_24f8, __rewrap_iter_2632, __rewrap_iter_287b,
    __rewrap_iter_296f, __rewrap_iter_2b69, __rewrap_iter_2b9f, __rewrap_iter_2ba5, __rewrap_iter_2ce4,
    __rewrap_iter_2e39, __rewrap_iter_2f0e, __rewrap_iter_2f38, __rewrap_iter_31b1, __rewrap_iter_31ce,
    __rewrap_iter_33c2, __rewrap_iter_34a7, __rewrap_iter_3513, __rewrap_iter_353b, __rewrap_iter_357a,
    __rewrap_iter_368d, __rewrap_iter_3981, __rewrap_iter_3a27, __rewrap_iter_3bee, __rewrap_iter_3bf9,
    __rewrap_iter_3e35, __rewrap_iter_3e94, __rewrap_iter_3eed, __rewrap_iter_4088, __rewrap_iter_41a9,
    __rewrap_iter_4211, __rewrap_iter_4443, __rewrap_iter_4537, __rewrap_iter_4865, __rewrap_iter_49b1,
    __rewrap_iter_513c, __rewrap_iter_51fc, __rewrap_iter_524d, __rewrap_iter_53ee, __rewrap_iter_553e,
    __rewrap_iter_556e, __rewrap_iter_5880, __rewrap_iter_5a8f, __rewrap_iter_5dee, __rewrap_iter_5f6d,
    __rewrap_iter_6011, __rewrap_iter_623d, __rewrap_iter_659f, __rewrap_iter_666b, __rewrap_iter_668b,
    __rewrap_iter_6a04, __rewrap_iter_6c09, __rewrap_iter_6dfd, __rewrap_iter_6f99, __rewrap_iter_6fa4,
    __rewrap_iter_725c, __rewrap_iter_7828, __rewrap_iter_7bc2, __rewrap_iter_7bc7, __rewrap_iter_7c9c,
    __rewrap_iter_7cb4, __rewrap_iter_7e21, __rewrap_iter_82e1, __rewrap_iter_84ea, __rewrap_iter_86dd,
    __rewrap_iter_8743, __rewrap_iter_88f5, __rewrap_iter_8baa, __rewrap_iter_8c05, __rewrap_iter_8c35,
    __rewrap_iter_909e, __rewrap_iter_930f, __rewrap_iter_9337, __rewrap_iter_9431, __rewrap_iter_948e,
    __rewrap_iter_94b7, __rewrap_iter_94c3, __rewrap_iter_9632, __rewrap_iter_981f, __rewrap_iter_99dd,
    __rewrap_iter_9d3a, __rewrap_iter_9ede, __rewrap_iter_9f54, __rewrap_iter_9f7d, __rewrap_iter_Allocation_ptr_f656,
    __rewrap_iter_BasePage_ptr_ptr_ff60, __rewrap_iter_Block_ptr_ptr_1968, __rewrap_iter_Block_ptr_ptr_28c8,
    __rewrap_iter_CallTarget_ptr_ea7b, __rewrap_iter_CaseInfo_ptr_dc80, __rewrap_iter_Case_ptr_68b1,
    __rewrap_iter_Cluster_ptr_ptr_5ab2, __rewrap_iter_EntryInfo_ptr_1048, __rewrap_iter_Flag_ptr_dea8,
    __rewrap_iter_FrameSummary_ptr_568d, __rewrap_iter_HeapBase_ptr_ptr_6f74, __rewrap_iter_Interval_ptr_6c2e,
    __rewrap_iter_Job_ptr_ptr_20ee, __rewrap_iter_MachineType_ptr_e2f1, __rewrap_iter_Node_ptr_ptr_8471,
    __rewrap_iter_Node_ptr_ptr_c16f, __rewrap_iter_Node_ptr_ptr_d37e, __rewrap_iter_Node_ptr_ptr_ptr_c13e,
    __rewrap_iter_OpIndex_ptr_e674, __rewrap_iter_OpIndex_ptr_ptr_9b78, __rewrap_iter_PooledPage_ptr_348b,
    __rewrap_iter_PreFinalizer_ptr_3ee6, __rewrap_iter_Sample_ptr_450b, __rewrap_iter_Sampler_ptr_ptr_cc28,
    __rewrap_iter_State_ptr_ptr_01ca, __rewrap_iter_State_ptr_ptr_9c8e, __rewrap_iter_String16_ptr_9081,
    __rewrap_iter_Tree_ptr_ptr_d128, __rewrap_iter_Type_ptr_3316, __rewrap_iter_UseInterval_ptr_a10d,
    __rewrap_iter_ValueKind_ptr_1a60, __rewrap_iter_ValueType_ptr_fa87, __rewrap_iter_Value_ptr_1acc,
    __rewrap_iter_Variable_ptr_ptr_8bc4, __rewrap_iter_WasmCode_ptr_ptr_4c24, __rewrap_iter_WasmExport_ptr_fc23,
    __rewrap_iter_Zone_ptr_ptr_3871, __rewrap_iter_a179, __rewrap_iter_a303, __rewrap_iter_a43f, __rewrap_iter_af99,
    __rewrap_iter_b0f7, __rewrap_iter_b5bd, __rewrap_iter_b6fe, __rewrap_iter_b711, __rewrap_iter_bc31,
    __rewrap_iter_bd01, __rewrap_iter_be94, __rewrap_iter_bf80, __rewrap_iter_c0e9, __rewrap_iter_c14b,
    __rewrap_iter_c38b, __rewrap_iter_c90d, __rewrap_iter_cda1, __rewrap_iter_cf5e, __rewrap_iter_csub_match_ptr_395d,
    __rewrap_iter_d11b, __rewrap_iter_d1c4, __rewrap_iter_d2c3, __rewrap_iter_d376, __rewrap_iter_d445,
    __rewrap_iter_d6b2, __rewrap_iter_db20, __rewrap_iter_db7b, __rewrap_iter_dd83, __rewrap_iter_e2ae,
    __rewrap_iter_e30a, __rewrap_iter_e5bd, __rewrap_iter_e653, __rewrap_iter_e81c, __rewrap_iter_e951,
    __rewrap_iter_eb87, __rewrap_iter_efac, __rewrap_iter_efb3, __rewrap_iter_efeb, __rewrap_iter_f32_ptr_f32_ptr_a995,
    __rewrap_iter_f5a9, __rewrap_iter_f603, __rewrap_iter_f64_ptr_f64_ptr_3aa2, __rewrap_iter_f80b, __rewrap_iter_f94b,
    __rewrap_iter_fa5d, __rewrap_iter_ff96, __rewrap_iter_fn_ptr_fn_ptr_252e, __rewrap_iter_i32_ptr_i32_ptr_1eb3,
    __rewrap_iter_i32_ptr_ptr_27c3, __rewrap_iter_i8_ptr_i8_ptr_65e7, __rewrap_iter_i8_ptr_ptr_c78d,
    __rewrap_iter_pair_i32_i32_ptr_41ac, __rewrap_iter_string_ptr_6f15, __rewrap_iter_u16_ptr_u16_ptr_246f,
    __rewrap_iter_u16_ptr_u16_ptr_6fdb, __rewrap_iter_u32_ptr_u32_ptr_7e41, __rewrap_iter_u8_ptr_u8_ptr_62e3,
    __rewrap_iter_usize_ptr_ptr_fdbd, __rewrap_iter_vector_u8_ptr_7515, __unwrap_iter_0234, __unwrap_iter_0376,
    __unwrap_iter_05b5, __unwrap_iter_06b2, __unwrap_iter_0774, __unwrap_iter_0c4d, __unwrap_iter_0cd1,
    __unwrap_iter_0cf2, __unwrap_iter_0d20, __unwrap_iter_0f5d, __unwrap_iter_0fde, __unwrap_iter_125a,
    __unwrap_iter_147e, __unwrap_iter_1bc1, __unwrap_iter_1e97, __unwrap_iter_1ede, __unwrap_iter_2525,
    __unwrap_iter_2631, __unwrap_iter_300e, __unwrap_iter_32b2, __unwrap_iter_34ba, __unwrap_iter_366b,
    __unwrap_iter_385b, __unwrap_iter_38fc, __unwrap_iter_39e3, __unwrap_iter_3abf, __unwrap_iter_41dc,
    __unwrap_iter_427f, __unwrap_iter_42c4, __unwrap_iter_4575, __unwrap_iter_457d, __unwrap_iter_45d7,
    __unwrap_iter_4699, __unwrap_iter_4acb, __unwrap_iter_4bb7, __unwrap_iter_4c14, __unwrap_iter_4cb0,
    __unwrap_iter_4ec7, __unwrap_iter_4fe8, __unwrap_iter_5132, __unwrap_iter_5720, __unwrap_iter_5a9d,
    __unwrap_iter_5e56, __unwrap_iter_6075, __unwrap_iter_613b, __unwrap_iter_6166, __unwrap_iter_624e,
    __unwrap_iter_68b3, __unwrap_iter_6a0c, __unwrap_iter_6aa8, __unwrap_iter_6e44, __unwrap_iter_6e8f,
    __unwrap_iter_712e, __unwrap_iter_7141, __unwrap_iter_739e, __unwrap_iter_749a, __unwrap_iter_75ac,
    __unwrap_iter_76c6, __unwrap_iter_76ec, __unwrap_iter_7a72, __unwrap_iter_7ba2, __unwrap_iter_7d40,
    __unwrap_iter_800a, __unwrap_iter_8229, __unwrap_iter_8303, __unwrap_iter_8306, __unwrap_iter_83f9,
    __unwrap_iter_843f, __unwrap_iter_84bc, __unwrap_iter_850b, __unwrap_iter_86de, __unwrap_iter_873e,
    __unwrap_iter_8bec, __unwrap_iter_8e94, __unwrap_iter_8ec0, __unwrap_iter_90d9, __unwrap_iter_927a,
    __unwrap_iter_947a, __unwrap_iter_9796, __unwrap_iter_9b92, __unwrap_iter_9dac, __unwrap_iter_9eed,
    __unwrap_iter_Allocation_ptr_ffc3, __unwrap_iter_BasePage_ptr_ptr_bf0f, __unwrap_iter_Block_ptr_ptr_dfdc,
    __unwrap_iter_Block_ptr_ptr_e8aa, __unwrap_iter_CallTarget_ptr_911a, __unwrap_iter_CaseInfo_ptr_b7ad,
    __unwrap_iter_Case_ptr_7676, __unwrap_iter_Cluster_ptr_ptr_0ac9, __unwrap_iter_EntryInfo_ptr_4ca0,
    __unwrap_iter_Flag_ptr_a122, __unwrap_iter_FrameSummary_ptr_658b, __unwrap_iter_HeapBase_ptr_ptr_6fe0,
    __unwrap_iter_Interval_ptr_c99d, __unwrap_iter_Job_ptr_ptr_a65d, __unwrap_iter_MachineType_ptr_5dda,
    __unwrap_iter_Node_ptr_ptr_785f, __unwrap_iter_Node_ptr_ptr_d11b, __unwrap_iter_Node_ptr_ptr_eb0f,
    __unwrap_iter_Node_ptr_ptr_ptr_77ad, __unwrap_iter_OpIndex_ptr_1faf, __unwrap_iter_OpIndex_ptr_ptr_7e96,
    __unwrap_iter_PooledPage_ptr_956f, __unwrap_iter_PreFinalizer_ptr_ffa8, __unwrap_iter_Sample_ptr_ab8e,
    __unwrap_iter_Sampler_ptr_ptr_ff1a, __unwrap_iter_State_ptr_ptr_2f75, __unwrap_iter_State_ptr_ptr_7886,
    __unwrap_iter_String16_ptr_dce5, __unwrap_iter_Tree_ptr_ptr_9357, __unwrap_iter_Type_ptr_739d,
    __unwrap_iter_UseInterval_ptr_d58f, __unwrap_iter_ValueKind_ptr_28ac, __unwrap_iter_ValueType_ptr_e31a,
    __unwrap_iter_Value_ptr_a5dc, __unwrap_iter_Variable_ptr_ptr_10aa, __unwrap_iter_WasmCode_ptr_ptr_5870,
    __unwrap_iter_WasmExport_ptr_a633, __unwrap_iter_Zone_ptr_ptr_3fcb, __unwrap_iter_a005, __unwrap_iter_a0b0,
    __unwrap_iter_a4a4, __unwrap_iter_a4e7, __unwrap_iter_a5ad, __unwrap_iter_a850, __unwrap_iter_a9e0,
    __unwrap_iter_aae9, __unwrap_iter_ac75, __unwrap_iter_b1ca, __unwrap_iter_b33a, __unwrap_iter_b3ed,
    __unwrap_iter_b65f, __unwrap_iter_b7e1, __unwrap_iter_b8ed, __unwrap_iter_bb07, __unwrap_iter_bc6a,
    __unwrap_iter_bcef, __unwrap_iter_bfab, __unwrap_iter_c075, __unwrap_iter_c1c3, __unwrap_iter_c23c,
    __unwrap_iter_c747, __unwrap_iter_c79b, __unwrap_iter_ca67, __unwrap_iter_cb76, __unwrap_iter_cf6c,
    __unwrap_iter_cf9e, __unwrap_iter_csub_match_ptr_d205, __unwrap_iter_d0e3, __unwrap_iter_d129, __unwrap_iter_d1f3,
    __unwrap_iter_d28b, __unwrap_iter_d2c3, __unwrap_iter_d490, __unwrap_iter_d4d9, __unwrap_iter_d5ab,
    __unwrap_iter_e1bf, __unwrap_iter_e2f9, __unwrap_iter_e3b7, __unwrap_iter_e659, __unwrap_iter_e815,
    __unwrap_iter_e8c5, __unwrap_iter_e98a, __unwrap_iter_e98c, __unwrap_iter_ecb8, __unwrap_iter_ed7a,
    __unwrap_iter_eeaa, __unwrap_iter_eec3, __unwrap_iter_efc1, __unwrap_iter_efe4, __unwrap_iter_f193,
    __unwrap_iter_f2b9, __unwrap_iter_f2e4, __unwrap_iter_f32_ptr_c86e, __unwrap_iter_f3c8, __unwrap_iter_f3ea,
    __unwrap_iter_f459, __unwrap_iter_f5a4, __unwrap_iter_f64_ptr_78d3, __unwrap_iter_f776, __unwrap_iter_f9a7,
    __unwrap_iter_f9cb, __unwrap_iter_fn_ptr_7af0, __unwrap_iter_i32_ptr_75bc, __unwrap_iter_i32_ptr_ptr_7e1d,
    __unwrap_iter_i8_ptr_c87f, __unwrap_iter_i8_ptr_ptr_6b33, __unwrap_iter_pair_i32_i32_ptr_af68,
    __unwrap_iter_string_ptr_a0a5, __unwrap_iter_u16_ptr_cd74, __unwrap_iter_u16_ptr_e878, __unwrap_iter_u32_ptr_9efb,
    __unwrap_iter_u8_ptr_6b9a, __unwrap_iter_usize_ptr_ptr_112e, __unwrap_iter_vector_u8_ptr_be19,
};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_35_16141,
    __Cr___unwrap_range_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_35_a8469,
    __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_0c89b,
    __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_d58ed,
    __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_f84f6,
    __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_0fcc7,
    __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_e98be,
    __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_1d9da,
    __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca, __rewrap_range_00e4, __rewrap_range_0280,
    __rewrap_range_0743, __rewrap_range_07d9, __rewrap_range_0a24, __rewrap_range_0b17, __rewrap_range_0b26,
    __rewrap_range_0c4d, __rewrap_range_0d4c, __rewrap_range_0d6d, __rewrap_range_0ed4, __rewrap_range_0f68,
    __rewrap_range_166e, __rewrap_range_16da, __rewrap_range_181c, __rewrap_range_1908, __rewrap_range_1ad2,
    __rewrap_range_1c2f, __rewrap_range_1e65, __rewrap_range_1f18, __rewrap_range_221a, __rewrap_range_22f3,
    __rewrap_range_2342, __rewrap_range_243c, __rewrap_range_25d2, __rewrap_range_26df, __rewrap_range_2a01,
    __rewrap_range_2ac3, __rewrap_range_2d38, __rewrap_range_2e0e, __rewrap_range_2e13, __rewrap_range_2ea4,
    __rewrap_range_2fab, __rewrap_range_31ea, __rewrap_range_324e, __rewrap_range_32fd, __rewrap_range_3455,
    __rewrap_range_3687, __rewrap_range_373a, __rewrap_range_3771, __rewrap_range_37d2, __rewrap_range_3821,
    __rewrap_range_38a1, __rewrap_range_39ba, __rewrap_range_3a3f, __rewrap_range_3aa7, __rewrap_range_3b39,
    __rewrap_range_3bc3, __rewrap_range_3c6f, __rewrap_range_4004, __rewrap_range_4014, __rewrap_range_4080,
    __rewrap_range_41d4, __rewrap_range_4207, __rewrap_range_4261, __rewrap_range_437f, __rewrap_range_43f7,
    __rewrap_range_4553, __rewrap_range_4624, __rewrap_range_4780, __rewrap_range_48a4, __rewrap_range_4a0f,
    __rewrap_range_51d9, __rewrap_range_539b, __rewrap_range_53b8, __rewrap_range_5822, __rewrap_range_5b46,
    __rewrap_range_5c23, __rewrap_range_5fd7, __rewrap_range_5fee, __rewrap_range_61fe, __rewrap_range_62c1,
    __rewrap_range_6419, __rewrap_range_64f0, __rewrap_range_6799, __rewrap_range_6852, __rewrap_range_6949,
    __rewrap_range_6954, __rewrap_range_6b02, __rewrap_range_6cf4, __rewrap_range_6e29, __rewrap_range_6e35,
    __rewrap_range_701a, __rewrap_range_70c5, __rewrap_range_742a, __rewrap_range_7b09, __rewrap_range_819b,
    __rewrap_range_848b, __rewrap_range_8695, __rewrap_range_87ea, __rewrap_range_8d36, __rewrap_range_9627,
    __rewrap_range_9845, __rewrap_range_996c, __rewrap_range_9973, __rewrap_range_9a53, __rewrap_range_9dd6,
    __rewrap_range_9e1b, __rewrap_range_9e22, __rewrap_range_9e3a, __rewrap_range_BasePage_ptr_ptr_afb7,
    __rewrap_range_Block_ptr_ptr_395e, __rewrap_range_Block_ptr_ptr_4bb7, __rewrap_range_CallTarget_ptr_2780,
    __rewrap_range_CaseInfo_ptr_7834, __rewrap_range_Case_ptr_Case_ptr_Case_ptr, __rewrap_range_Cluster_ptr_ptr_8b31,
    __rewrap_range_EntryInfo_ptr_dc05, __rewrap_range_Flag_ptr_Flag_ptr_Flag_ptr, __rewrap_range_FrameSummary_ptr_deeb,
    __rewrap_range_HeapBase_ptr_ptr_c038, __rewrap_range_Interval_ptr_7698, __rewrap_range_Job_ptr_ptr_5552,
    __rewrap_range_MemoryRange_ptr_2e73, __rewrap_range_Node_ptr_ptr_0b32, __rewrap_range_Node_ptr_ptr_1181,
    __rewrap_range_Node_ptr_ptr_2a82, __rewrap_range_Node_ptr_ptr_ptr_4cfe, __rewrap_range_OpIndex_ptr_156b,
    __rewrap_range_OpIndex_ptr_ptr_5047, __rewrap_range_PooledPage_ptr_8975, __rewrap_range_PreFinalizer_ptr_8837,
    __rewrap_range_Sampler_ptr_ptr_bd2e, __rewrap_range_State_ptr_ptr_70a9, __rewrap_range_State_ptr_ptr_f999,
    __rewrap_range_String16_ptr_19fd, __rewrap_range_Tree_ptr_ptr_99f3, __rewrap_range_UseInterval_ptr_0ce4,
    __rewrap_range_V_Object_ptr_05f9, __rewrap_range_ValueType_ptr_4084, __rewrap_range_Value_ptr_Value_ptr_Value_ptr,
    __rewrap_range_WasmCode_ptr_ptr_4b25, __rewrap_range_WasmExport_ptr_3fae, __rewrap_range_Zone_ptr_ptr_be57,
    __rewrap_range_a144, __rewrap_range_a15f, __rewrap_range_a21d, __rewrap_range_a276, __rewrap_range_a2c5,
    __rewrap_range_a3e1, __rewrap_range_a4ca, __rewrap_range_a6e0, __rewrap_range_a78c, __rewrap_range_a790,
    __rewrap_range_a805, __rewrap_range_a813, __rewrap_range_aad9, __rewrap_range_ab94, __rewrap_range_acd6,
    __rewrap_range_aef2, __rewrap_range_af18, __rewrap_range_b463, __rewrap_range_b47a, __rewrap_range_b69d,
    __rewrap_range_b8a2, __rewrap_range_ba87, __rewrap_range_baaa, __rewrap_range_bcda, __rewrap_range_bf23,
    __rewrap_range_bf23_unique_ptr_IdleTask_ptr_ptr, __rewrap_range_c04a, __rewrap_range_c23c, __rewrap_range_c3b8,
    __rewrap_range_c494, __rewrap_range_c59b, __rewrap_range_c69c, __rewrap_range_c6aa, __rewrap_range_cb2a,
    __rewrap_range_cb46, __rewrap_range_cc20, __rewrap_range_cf37, __rewrap_range_cfea,
    __rewrap_range_const_Sample_ptr_288b, __rewrap_range_const_Type_ptr_a100, __rewrap_range_const_f32_ptr_517d,
    __rewrap_range_const_f64_ptr_e33e, __rewrap_range_const_fn_ptr_99b9, __rewrap_range_const_i32_ptr_9f48,
    __rewrap_range_const_i8_ptr_ptr_66e7, __rewrap_range_const_string_ptr_89a3, __rewrap_range_const_u16_ptr_cc02,
    __rewrap_range_const_u16_ptr_de6c, __rewrap_range_const_u32_ptr_0b3e, __rewrap_range_const_u8_ptr_5ee3,
    __rewrap_range_const_usize_ptr_e00c, __rewrap_range_d00c, __rewrap_range_d16d, __rewrap_range_d436,
    __rewrap_range_d445, __rewrap_range_d739, __rewrap_range_d771, __rewrap_range_d8d6, __rewrap_range_d99e,
    __rewrap_range_dbe7, __rewrap_range_de0f, __rewrap_range_def5, __rewrap_range_e128, __rewrap_range_e1e0,
    __rewrap_range_e38f, __rewrap_range_e5c1, __rewrap_range_e772, __rewrap_range_ea88, __rewrap_range_eb54,
    __rewrap_range_eb8b, __rewrap_range_ebce, __rewrap_range_ee5f, __rewrap_range_f1f0, __rewrap_range_f219,
    __rewrap_range_f2e6, __rewrap_range_f32_ptr_f32_ptr_f32_ptr, __rewrap_range_f5ab,
    __rewrap_range_f64_ptr_f64_ptr_f64_ptr, __rewrap_range_f661, __rewrap_range_f6bf, __rewrap_range_f6cc,
    __rewrap_range_f895, __rewrap_range_f996, __rewrap_range_fa79, __rewrap_range_fbcb, __rewrap_range_ffbd,
    __rewrap_range_fn_ptr_fn_ptr_fn_ptr, __rewrap_range_i32_ptr_i32_ptr_i32_ptr, __rewrap_range_i32_ptr_ptr_6a77,
    __rewrap_range_string_ptr_string_ptr_string_ptr, __rewrap_range_u16_ptr_u16_ptr_u16_ptr,
    __rewrap_range_u32_ptr_u32_ptr_u32_ptr, __rewrap_range_u8_ptr_u8_ptr_u8_ptr, __rewrap_range_usize_ptr_ptr_ae78,
    __rewrap_range_usize_ptr_usize_ptr_usize_ptr, __unwrap_range_024a, __unwrap_range_02bc, __unwrap_range_02d8,
    __unwrap_range_0323, __unwrap_range_03e6, __unwrap_range_066b, __unwrap_range_0672, __unwrap_range_097d,
    __unwrap_range_0a37, __unwrap_range_0acb, __unwrap_range_0b4f, __unwrap_range_0bec, __unwrap_range_0efd,
    __unwrap_range_1164, __unwrap_range_1276, __unwrap_range_127b, __unwrap_range_1721, __unwrap_range_197b,
    __unwrap_range_1d2f, __unwrap_range_1e31, __unwrap_range_20fd, __unwrap_range_21a8, __unwrap_range_2207,
    __unwrap_range_2210, __unwrap_range_2254, __unwrap_range_2330, __unwrap_range_2450, __unwrap_range_2530,
    __unwrap_range_25e0, __unwrap_range_2ae5, __unwrap_range_2b37, __unwrap_range_2c1e, __unwrap_range_2c37,
    __unwrap_range_2c65, __unwrap_range_2d6f, __unwrap_range_2da3, __unwrap_range_2e1b, __unwrap_range_2fff,
    __unwrap_range_3036, __unwrap_range_3140, __unwrap_range_34ef, __unwrap_range_39c4, __unwrap_range_3af8,
    __unwrap_range_3b56, __unwrap_range_3d90, __unwrap_range_412f, __unwrap_range_4241, __unwrap_range_4374,
    __unwrap_range_4532, __unwrap_range_46cb, __unwrap_range_47f5, __unwrap_range_47ff, __unwrap_range_485c,
    __unwrap_range_489f, __unwrap_range_4bb3, __unwrap_range_4be7, __unwrap_range_4c99, __unwrap_range_4d6c,
    __unwrap_range_4d99, __unwrap_range_4e28, __unwrap_range_52d2, __unwrap_range_5308, __unwrap_range_58b3,
    __unwrap_range_590f, __unwrap_range_5c48, __unwrap_range_5d60, __unwrap_range_6136, __unwrap_range_6250,
    __unwrap_range_6451, __unwrap_range_65f5, __unwrap_range_6988, __unwrap_range_6a2d, __unwrap_range_6bf8,
    __unwrap_range_6c2d, __unwrap_range_6f24, __unwrap_range_6f35, __unwrap_range_6f54, __unwrap_range_707d,
    __unwrap_range_7167, __unwrap_range_7324, __unwrap_range_7494, __unwrap_range_76eb, __unwrap_range_7c4c,
    __unwrap_range_7f26, __unwrap_range_7f8a, __unwrap_range_82d1, __unwrap_range_8481, __unwrap_range_8587,
    __unwrap_range_88ea, __unwrap_range_89bd, __unwrap_range_89c8, __unwrap_range_8c00, __unwrap_range_8d03,
    __unwrap_range_8d28, __unwrap_range_8da9, __unwrap_range_8e37, __unwrap_range_9129, __unwrap_range_93a3,
    __unwrap_range_98eb, __unwrap_range_99de, __unwrap_range_9a02, __unwrap_range_9af9, __unwrap_range_9b1f,
    __unwrap_range_9bd6, __unwrap_range_BasePage_ptr_ptr_b646, __unwrap_range_CallTarget_ptr_CallTarget_ptr,
    __unwrap_range_CaseInfo_ptr_CaseInfo_ptr, __unwrap_range_Case_ptr_Case_ptr,
    __unwrap_range_Cluster_ptr_ptr_Cluster_ptr_ptr, __unwrap_range_EntryInfo_ptr_EntryInfo_ptr,
    __unwrap_range_Flag_ptr_Flag_ptr, __unwrap_range_FrameSummary_ptr_b2d8, __unwrap_range_HeapBase_ptr_ptr_7693,
    __unwrap_range_Interval_ptr_Interval_ptr, __unwrap_range_Job_ptr_ptr_Job_ptr_ptr,
    __unwrap_range_MemoryRange_ptr_MemoryRange_ptr, __unwrap_range_Node_ptr_ptr_ptr_0df0,
    __unwrap_range_OpIndex_ptr_OpIndex_ptr, __unwrap_range_OpIndex_ptr_ptr_OpIndex_ptr_ptr,
    __unwrap_range_PooledPage_ptr_PooledPage_ptr, __unwrap_range_PreFinalizer_ptr_293a,
    __unwrap_range_Sampler_ptr_ptr_Sampler_ptr_ptr, __unwrap_range_String16_ptr_String16_ptr,
    __unwrap_range_Tree_ptr_ptr_Tree_ptr_ptr, __unwrap_range_UseInterval_ptr_UseInterval_ptr,
    __unwrap_range_V_Object_ptr_V_Object_ptr, __unwrap_range_ValueType_ptr_ValueType_ptr,
    __unwrap_range_Value_ptr_Value_ptr, __unwrap_range_WasmCode_ptr_ptr_11f0,
    __unwrap_range_WasmExport_ptr_WasmExport_ptr, __unwrap_range_Zone_ptr_ptr_Zone_ptr_ptr, __unwrap_range_a060,
    __unwrap_range_a26f, __unwrap_range_a584, __unwrap_range_a5d4, __unwrap_range_a62d, __unwrap_range_a6a1,
    __unwrap_range_a750, __unwrap_range_ada3, __unwrap_range_adf8, __unwrap_range_ae5a, __unwrap_range_af0a,
    __unwrap_range_afe4, __unwrap_range_b166, __unwrap_range_b16a, __unwrap_range_b1e5, __unwrap_range_b355,
    __unwrap_range_b8d0, __unwrap_range_bdf1, __unwrap_range_be71, __unwrap_range_bfde, __unwrap_range_c03f,
    __unwrap_range_c433, __unwrap_range_c5c8, __unwrap_range_c789, __unwrap_range_c895, __unwrap_range_c8d0,
    __unwrap_range_c9f1, __unwrap_range_cb2c, __unwrap_range_cd51, __unwrap_range_ce35, __unwrap_range_cf50,
    __unwrap_range_const_Sample_ptr_fb76, __unwrap_range_const_Type_ptr_const_Type_ptr,
    __unwrap_range_const_f32_ptr_const_f32_ptr, __unwrap_range_const_f64_ptr_const_f64_ptr,
    __unwrap_range_const_fn_ptr_const_fn_ptr, __unwrap_range_const_i32_ptr_const_i32_ptr,
    __unwrap_range_const_i8_ptr_ptr_6af6, __unwrap_range_const_string_ptr_d7c9,
    __unwrap_range_const_u32_ptr_const_u32_ptr, __unwrap_range_const_u8_ptr_const_u8_ptr,
    __unwrap_range_const_usize_ptr_const_usize_ptr, __unwrap_range_d1c2, __unwrap_range_d200, __unwrap_range_d308,
    __unwrap_range_d311, __unwrap_range_d65d, __unwrap_range_da21, __unwrap_range_db21, __unwrap_range_db3f,
    __unwrap_range_dd83, __unwrap_range_deaf, __unwrap_range_e1c0, __unwrap_range_e272, __unwrap_range_e309,
    __unwrap_range_e427, __unwrap_range_e4f5, __unwrap_range_e57f, __unwrap_range_e6cc, __unwrap_range_e995,
    __unwrap_range_e9bc, __unwrap_range_ebe8, __unwrap_range_ed15, __unwrap_range_f111, __unwrap_range_f140,
    __unwrap_range_f15b, __unwrap_range_f2b3, __unwrap_range_f32_ptr_f32_ptr, __unwrap_range_f340,
    __unwrap_range_f64_ptr_f64_ptr, __unwrap_range_f725, __unwrap_range_f7b9, __unwrap_range_f881, __unwrap_range_f98a,
    __unwrap_range_f98d, __unwrap_range_fa2d, __unwrap_range_fd51, __unwrap_range_fd52, __unwrap_range_fdb6,
    __unwrap_range_fdd1, __unwrap_range_fn_ptr_fn_ptr, __unwrap_range_i32_ptr_i32_ptr,
    __unwrap_range_i32_ptr_ptr_i32_ptr_ptr, __unwrap_range_string_ptr_string_ptr, __unwrap_range_u16_ptr_u16_ptr,
    __unwrap_range_u32_ptr_u32_ptr, __unwrap_range_u8_ptr_u8_ptr, __unwrap_range_usize_ptr_ptr_usize_ptr_ptr,
    __unwrap_range_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_MemoryRange;
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_1bb5, reverse_iterator_542c, reverse_iterator_CaseInfo_ptr, reverse_iterator_Case_ptr,
    reverse_iterator_Tree_ptr_ptr, reverse_iterator_WasmExport_ptr, reverse_iterator___wrap_iter_CaseInfo_ptr,
    reverse_iterator___wrap_iter_WasmExport_ptr, reverse_iterator_ca97, reverse_iterator_f23d,
    reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_0d59, __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d, __wrap_iter_AddressRegion_ptr,
    __wrap_iter_BasePage_ptr_ptr, __wrap_iter_CaseInfo_ptr, __wrap_iter_MemoryRange_ptr,
    __wrap_iter_Tagged_HeapObject_ptr, __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_WasmExport_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_ed40, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile,
    unique_ptr_DelayedEventBase, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_2ec75,
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_81ca7,
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_d1ebc,
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_3f422,
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_8170d,
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_fbeea,
    __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_0b7a2,
    __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_d7d35,
    __Cr___constexpr_memmove_u16_const_u16_u16_ptr_u16_ptr___element_count_207_86631,
    __Cr___constexpr_memmove_u16_const_u16_u16_ptr_u16_ptr___element_count_207_c1719, __constexpr_memmove_05c2,
    __constexpr_memmove_0b7c, __constexpr_memmove_0ea6, __constexpr_memmove_103e, __constexpr_memmove_18c8,
    __constexpr_memmove_1aeb, __constexpr_memmove_1bcc, __constexpr_memmove_2297, __constexpr_memmove_22e4,
    __constexpr_memmove_22f4, __constexpr_memmove_2dd8, __constexpr_memmove_33d4, __constexpr_memmove_3804,
    __constexpr_memmove_3ea4, __constexpr_memmove_4aec, __constexpr_memmove_5637, __constexpr_memmove_5782,
    __constexpr_memmove_5c0c, __constexpr_memmove_5c95, __constexpr_memmove_66b2, __constexpr_memmove_6736,
    __constexpr_memmove_6842, __constexpr_memmove_6881, __constexpr_memmove_6ad7, __constexpr_memmove_742b,
    __constexpr_memmove_75a7, __constexpr_memmove_7618, __constexpr_memmove_893f, __constexpr_memmove_8d71,
    __constexpr_memmove_8fcb, __constexpr_memmove_9038, __constexpr_memmove_9544, __constexpr_memmove_9b32,
    __constexpr_memmove_9c5a, __constexpr_memmove_AddressRegion_AddressRegion,
    __constexpr_memmove_Allocation_const_Allocation, __constexpr_memmove_BasePage_ptr_BasePage_ptr,
    __constexpr_memmove_BasicBlock_ptr_BasicBlock_ptr, __constexpr_memmove_BasicBlock_ptr_d09f,
    __constexpr_memmove_Block_ptr_Block_ptr, __constexpr_memmove_CachedScript_ptr_f888,
    __constexpr_memmove_CallTarget_CallTarget, __constexpr_memmove_CaseInfo_CaseInfo,
    __constexpr_memmove_CaseInfo_const_CaseInfo, __constexpr_memmove_Case_Case,
    __constexpr_memmove_Cluster_ptr_Cluster_ptr, __constexpr_memmove_CoverageBlock_0dd5,
    __constexpr_memmove_EntryInfo_EntryInfo, __constexpr_memmove_Flag_Flag,
    __constexpr_memmove_HeapBase_ptr_HeapBase_ptr, __constexpr_memmove_HeapEntry_ptr_HeapEntry_ptr,
    __constexpr_memmove_Instruction_ptr_Instruction_ptr, __constexpr_memmove_Interval_Interval,
    __constexpr_memmove_Interval_const_Interval, __constexpr_memmove_Job_ptr_Job_ptr,
    __constexpr_memmove_LargePage_ptr_LargePage_ptr, __constexpr_memmove_LiftoffVarState_LiftoffVarState,
    __constexpr_memmove_MachineType_const_MachineType, __constexpr_memmove_ModuleTypeIndex_db05,
    __constexpr_memmove_MoveListener_ptr_5aa0, __constexpr_memmove_MoveOperands_ptr_f84d,
    __constexpr_memmove_MutablePage_ptr_MutablePage_ptr, __constexpr_memmove_MutablePage_ptr_a498,
    __constexpr_memmove_Node_ptr_const_Node_ptr, __constexpr_memmove_Node_ptr_ptr_Node_ptr_ptr,
    __constexpr_memmove_NormalPage_ptr_NormalPage_ptr, __constexpr_memmove_ObjectData_ptr_ObjectData_ptr,
    __constexpr_memmove_OpIndex_OpIndex, __constexpr_memmove_OpIndex_ptr_OpIndex_ptr,
    __constexpr_memmove_PreFinalizer_PreFinalizer, __constexpr_memmove_ReadOnlyPage_ptr_0e45,
    __constexpr_memmove_RpoNumber_ptr_RpoNumber_ptr, __constexpr_memmove_SampleInfo_ptr_SampleInfo_ptr,
    __constexpr_memmove_Sample_const_Sample, __constexpr_memmove_Sampler_ptr_Sampler_ptr,
    __constexpr_memmove_ShuffleWindow_ShuffleWindow, __constexpr_memmove_SnapshotData_ptr_3b04,
    __constexpr_memmove_SnapshotData_ptr_3ee4, __constexpr_memmove_SnapshotData_ptr_442f,
    __constexpr_memmove_SnapshotData_ptr_4dea, __constexpr_memmove_SnapshotData_ptr_6ef7,
    __constexpr_memmove_SnapshotData_ptr_757b, __constexpr_memmove_SnapshotData_ptr_8157,
    __constexpr_memmove_SnapshotData_ptr_8c09, __constexpr_memmove_SnapshotData_ptr_8c1b,
    __constexpr_memmove_SnapshotData_ptr_b4ab, __constexpr_memmove_SnapshotData_ptr_c683,
    __constexpr_memmove_SpillSlotInfo_SpillSlotInfo, __constexpr_memmove_Tagged_Context_5f89,
    __constexpr_memmove_Tagged_Context_Tagged_Context, __constexpr_memmove_Tree_ptr_Tree_ptr,
    __constexpr_memmove_Type_const_Type, __constexpr_memmove_UseInterval_UseInterval,
    __constexpr_memmove_UsePosition_ptr_UsePosition_ptr, __constexpr_memmove_ValueKind_const_ValueKind,
    __constexpr_memmove_ValueNode_ptr_ValueNode_ptr, __constexpr_memmove_ValueType_ValueType,
    __constexpr_memmove_ValueType_const_ValueType, __constexpr_memmove_Value_Value,
    __constexpr_memmove_Variable_ptr_const_Variable_ptr, __constexpr_memmove_Vector_const_u8_Vector_const_u8,
    __constexpr_memmove_WasmCode_ptr_WasmCode_ptr, __constexpr_memmove_WasmExport_WasmExport,
    __constexpr_memmove_WasmExport_const_WasmExport, __constexpr_memmove_Zone_ptr_Zone_ptr,
    __constexpr_memmove___state_i8_ptr___state_i8_ptr, __constexpr_memmove_a0d9, __constexpr_memmove_a603,
    __constexpr_memmove_a620, __constexpr_memmove_a8f3, __constexpr_memmove_a952, __constexpr_memmove_affd,
    __constexpr_memmove_b536, __constexpr_memmove_b594, __constexpr_memmove_bb57, __constexpr_memmove_bc7f,
    __constexpr_memmove_c041, __constexpr_memmove_c46c, __constexpr_memmove_c5df, __constexpr_memmove_c74b,
    __constexpr_memmove_c807, __constexpr_memmove_cc6c, __constexpr_memmove_cca8, __constexpr_memmove_cff4,
    __constexpr_memmove_const_Block_ptr_const_Block_ptr, __constexpr_memmove_const_i8_ptr_const_i8_ptr,
    __constexpr_memmove_db3c, __constexpr_memmove_e169, __constexpr_memmove_e8f5, __constexpr_memmove_edbb,
    __constexpr_memmove_ef19, __constexpr_memmove_f1ed, __constexpr_memmove_f24f, __constexpr_memmove_f2ce,
    __constexpr_memmove_f32_const_f32, __constexpr_memmove_f32_f32, __constexpr_memmove_f64_const_f64,
    __constexpr_memmove_f64_f64, __constexpr_memmove_f856, __constexpr_memmove_f8b0, __constexpr_memmove_f970,
    __constexpr_memmove_fc47, __constexpr_memmove_fcc3, __constexpr_memmove_fn_const_fn, __constexpr_memmove_fn_fn,
    __constexpr_memmove_i32_const_i32, __constexpr_memmove_i32_i32, __constexpr_memmove_i32_ptr_i32_ptr,
    __constexpr_memmove_i8_const_i8, __constexpr_memmove_u16_u16, __constexpr_memmove_u32_const_u32,
    __constexpr_memmove_u32_u32, __constexpr_memmove_u8_const_u8, __constexpr_memmove_u8_u8,
    __constexpr_memmove_usize_const_usize, __constexpr_memmove_usize_ptr_usize_ptr, __constexpr_memmove_usize_usize,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61, pair_InstanceType_MapRef,
    pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32, pair_const_PendingAssessment_ptr_i32, pair_i32_Node_ptr,
    pair_i32_V8StackTraceId, pair_i32_usize, pair_span_const_u8_f2cd, pair_span_const_u8_span_const_u8,
    pair_usize_const_i8_ptr,
};
use crate::src::copies::lib::__vector::vector::{vector_DeserializationUnit, vector_u8};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::debug::debug_coverage::CoverageBlock;
use crate::src::execution::frames::FrameSummary;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{
    DirectHandleUnchecked_JSMessageObject, DirectHandleUnchecked_SourceTextModule, Handle_InState_SourceTextModule_5_6,
    Handle_TrustedObject,
};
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
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::tagged::{Tagged_Context, Tagged_HeapObject, Tagged_NativeContext};
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo};
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, CpuProfile_SampleInfo};
use crate::src::regexp::regexp_ast::{Interval, Tree};
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::sort_builtins::Cluster;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{CallTarget, WasmExport};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::json::State;

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_58_1735d(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __result: *mut *mut Formatter_State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_0b7a2(
        __result, __first, n,
    );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_i8_ptr_const_i8_ptr(
    __first: *const *const i8,
    __last: *const *const i8,
    __result: *mut *const i8,
) -> __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const_i8_ptr_const_i8_ptr(__result, __first, n);
    __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_i8_i8(
    __first: *const i8,
    __last: *const i8,
    __result: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i8_const_i8(__result, __first, n);
    __in_out_result_const_i8_ptr_i8_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_const_u16_u16_u16_ptr_u16_ptr_u16_ptr_58_8dbd7(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_u16_const_u16_u16_ptr_u16_ptr___element_count_207_86631(__result, __first, n);
    __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_f64_f64(
    __first: *const f64,
    __last: *const f64,
    __result: *mut f64,
) -> __in_out_result_const_f64_ptr_f64_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f64_const_f64(__result, __first, n);
    __in_out_result_const_f64_ptr_f64_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_f32_f32(
    __first: *const f32,
    __last: *const f32,
    __result: *mut f32,
) -> __in_out_result_const_f32_ptr_f32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f32_const_f32(__result, __first, n);
    __in_out_result_const_f32_ptr_f32_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_i32_i32(
    __first: *const i32,
    __last: *const i32,
    __result: *mut i32,
) -> __in_out_result_const_i32_ptr_i32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i32_const_i32(__result, __first, n);
    __in_out_result_const_i32_ptr_i32_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_u8_u8(
    __first: *const u8,
    __last: *const u8,
    __result: *mut u8,
) -> __in_out_result_const_u8_ptr_u8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_u8_const_u8(__result, __first, n);
    __in_out_result_const_u8_ptr_u8_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_u32_u32(
    __first: *const u32,
    __last: *const u32,
    __result: *mut u32,
) -> __in_out_result_const_u32_ptr_u32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_u32_const_u32(__result, __first, n);
    __in_out_result_const_u32_ptr_u32_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_usize_usize(
    __first: *const usize,
    __last: *const usize,
    __result: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_usize_const_usize(__result, __first, n);
    __in_out_result_const_usize_ptr_usize_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_const_u16_u16_u16_ptr_u16_ptr_u16_ptr_58_a5265(
    __first: *const u16,
    __last: *const u16,
    __result: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_u16_const_u16_u16_ptr_u16_ptr___element_count_207_c1719(__result, __first, n);
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Allocation_Allocation(
    __first: *const AllocationProfile_Allocation,
    __last: *const AllocationProfile_Allocation,
    __result: *mut AllocationProfile_Allocation,
) -> __in_out_result_929c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Allocation_const_Allocation(__result, __first, n);
    __in_out_result_929c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Sample_Sample(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
    __result: *mut AllocationProfile_Sample,
) -> __in_out_result_const_Sample_ptr_Sample_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Sample_const_Sample(__result, __first, n);
    __in_out_result_const_Sample_ptr_Sample_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_fa7c(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) -> __in_out_result_46bb {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6842(__result, __first, n);
    __in_out_result_46bb { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2445(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
    __result: *mut Isolate_UseCounterFeature,
) -> __in_out_result_fcc5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_742b(__result, __first, n);
    __in_out_result_fcc5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5f82(
    __first: *const DiscriminatedUnion_f0d8,
    __last: *const DiscriminatedUnion_f0d8,
    __result: *mut DiscriminatedUnion_f0d8,
) -> __in_out_result_7cd5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_103e(__result, __first, n);
    __in_out_result_7cd5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9420(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
    __result: *mut CodeEntryAndPosition,
) -> __in_out_result_8b59 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_18c8(__result, __first, n);
    __in_out_result_8b59 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5a78(
    __first: *const CoverageBlock,
    __last: *const CoverageBlock,
    __result: *mut CoverageBlock,
) -> __in_out_result_e004 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CoverageBlock_0dd5(__result, __first, n);
    __in_out_result_e004 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_10bf(
    __first: *const DirectHandleUnchecked_JSMessageObject,
    __last: *const DirectHandleUnchecked_JSMessageObject,
    __result: *mut DirectHandleUnchecked_JSMessageObject,
) -> __in_out_result_cc7f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_bc7f(__result, __first, n);
    __in_out_result_cc7f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_b4b0(
    __first: *const DirectHandleUnchecked_SourceTextModule,
    __last: *const DirectHandleUnchecked_SourceTextModule,
    __result: *mut DirectHandleUnchecked_SourceTextModule,
) -> __in_out_result_76ca {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_5c0c(__result, __first, n);
    __in_out_result_76ca { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_43ce(
    __first: *const LocalUnchecked_Message,
    __last: *const LocalUnchecked_Message,
    __result: *mut LocalUnchecked_Message,
) -> __in_out_result_dfde {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_8fcb(__result, __first, n);
    __in_out_result_dfde { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_cbe9(
    __first: *const LocalUnchecked_Module,
    __last: *const LocalUnchecked_Module,
    __result: *mut LocalUnchecked_Module,
) -> __in_out_result_9387 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2297(__result, __first, n);
    __in_out_result_9387 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_baf0(
    __first: *const MachineRepresentation,
    __last: *const MachineRepresentation,
    __result: *mut MachineRepresentation,
) -> __in_out_result_bc5e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6ad7(__result, __first, n);
    __in_out_result_bc5e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_MachineType_MachineType(
    __first: *const MachineType,
    __last: *const MachineType,
    __result: *mut MachineType,
) -> __in_out_result_8b7a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MachineType_const_MachineType(__result, __first, n);
    __in_out_result_8b7a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_8594(
    __first: *const PinnedObjectEntry,
    __last: *const PinnedObjectEntry,
    __result: *mut PinnedObjectEntry,
) -> __in_out_result_4858 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_9544(__result, __first, n);
    __in_out_result_4858 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_91b0(
    __first: *const SerializeEmbedderFieldsCallback,
    __last: *const SerializeEmbedderFieldsCallback,
    __result: *mut SerializeEmbedderFieldsCallback,
) -> __in_out_result_96db {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_3804(__result, __first, n);
    __in_out_result_96db { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2493(
    __first: *const Tagged_Context,
    __last: *const Tagged_Context,
    __result: *mut Tagged_Context,
) -> __in_out_result_2899 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Tagged_Context_5f89(__result, __first, n);
    __in_out_result_2899 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_CaseInfo_CaseInfo(
    __first: *const CaseInfo,
    __last: *const CaseInfo,
    __result: *mut CaseInfo,
) -> __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CaseInfo_const_CaseInfo(__result, __first, n);
    __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Type_Type(
    __first: *const Type,
    __last: *const Type,
    __result: *mut Type,
) -> __in_out_result_const_Type_ptr_Type_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Type_const_Type(__result, __first, n);
    __in_out_result_const_Type_ptr_Type_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Block_ptr_const_Block_ptr(
    __first: *mut *const Block,
    __last: *mut *const Block,
    __result: *mut *const Block,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_const_Block_ptr_const_Block_ptr(__result, __first, n);
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Interval_Interval(
    __first: *const Interval,
    __last: *const Interval,
    __result: *mut Interval,
) -> __in_out_result_const_Interval_ptr_Interval_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Interval_const_Interval(__result, __first, n);
    __in_out_result_const_Interval_ptr_Interval_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_08bd(
    __first: *const ModuleTypeIndex,
    __last: *const ModuleTypeIndex,
    __result: *mut ModuleTypeIndex,
) -> __in_out_result_f29c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ModuleTypeIndex_db05(__result, __first, n);
    __in_out_result_f29c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ValueKind_ValueKind(
    __first: *const ValueKind,
    __last: *const ValueKind,
    __result: *mut ValueKind,
) -> __in_out_result_899c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ValueKind_const_ValueKind(__result, __first, n);
    __in_out_result_899c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ValueType_ValueType(
    __first: *const ValueType,
    __last: *const ValueType,
    __result: *mut ValueType,
) -> __in_out_result_3610 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ValueType_const_ValueType(__result, __first, n);
    __in_out_result_3610 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_WasmExport_WasmExport(
    __first: *const WasmExport,
    __last: *const WasmExport,
    __result: *mut WasmExport,
) -> __in_out_result_09f4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmExport_const_WasmExport(__result, __first, n);
    __in_out_result_09f4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_BasePage_ptr_BasePage_ptr(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __result: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BasePage_ptr_BasePage_ptr(__result, __first, n);
    __in_out_result_BasePage_ptr_ptr_b9d9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_HeapBase_ptr_HeapBase_ptr(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __result: *mut *mut HeapBase,
) -> __in_out_result_HeapBase_ptr_ptr_096a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_HeapBase_ptr_HeapBase_ptr(__result, __first, n);
    __in_out_result_HeapBase_ptr_ptr_096a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_MoveListener_ptr_677f(
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __result: *mut *mut MoveListener,
) -> __in_out_result_be2c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MoveListener_ptr_5aa0(__result, __first, n);
    __in_out_result_be2c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_PreFinalizer_PreFinalizer(
    __first: *mut PreFinalizer,
    __last: *mut PreFinalizer,
    __result: *mut PreFinalizer,
) -> __in_out_result_PreFinalizer_ptr_92f9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_PreFinalizer_PreFinalizer(__result, __first, n);
    __in_out_result_PreFinalizer_ptr_92f9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_106d(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __result: *mut *mut StatsCollector_AllocationObserver,
) -> __in_out_result_e9ea {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_05c2(__result, __first, n);
    __in_out_result_e9ea { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_8bf9(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __result: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> __in_out_result_ebd2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_22e4(__result, __first, n);
    __in_out_result_ebd2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_f64_f64(
    __first: *mut f64,
    __last: *mut f64,
    __result: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f64_f64(__result, __first, n);
    __in_out_result_f64_ptr_f64_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_f32_f32(
    __first: *mut f32,
    __last: *mut f32,
    __result: *mut f32,
) -> __in_out_result_f32_ptr_f32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f32_f32(__result, __first, n);
    __in_out_result_f32_ptr_f32_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_i32_ptr_i32_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __result: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i32_ptr_i32_ptr(__result, __first, n);
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_i32_i32(
    __first: *mut i32,
    __last: *mut i32,
    __result: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_i32_i32(__result, __first, n);
    __in_out_result_i32_ptr_i32_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl___state_i8_ptr___state_i8_ptr(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __result: *mut *mut __state_i8,
) -> __in_out_result_c4be {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove___state_i8_ptr___state_i8_ptr(__result, __first, n);
    __in_out_result_c4be { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_45ba(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> __in_out_result_16f0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_9c5a(__result, __first, n);
    __in_out_result_16f0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6f28(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __result: *mut *mut pair_i32_V8StackTraceId,
) -> __in_out_result_d8d4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a603(__result, __first, n);
    __in_out_result_d8d4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5993(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __result: *mut *mut pair_usize_usize,
) -> __in_out_result_947e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_4aec(__result, __first, n);
    __in_out_result_947e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d3fc(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __result: *mut *mut pair_Tagged_String__i32,
) -> __in_out_result_e60d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_bb57(__result, __first, n);
    __in_out_result_e60d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6ac3(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __result: *mut *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_80c2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_1bcc(__result, __first, n);
    __in_out_result_80c2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_8270(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_82af {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_9b32(__result, __first, n);
    __in_out_result_82af { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6c2c(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __result: *mut *mut unique_ptr_IdleTask,
) -> __in_out_result_99ce {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_affd(__result, __first, n);
    __in_out_result_99ce { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_faba(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __result: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_001b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fcc3(__result, __first, n);
    __in_out_result_001b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_097f(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __result: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> __in_out_result_67e9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f1ed(__result, __first, n);
    __in_out_result_67e9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ade6(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __result: *mut *mut unique_ptr_DelayedEventBase,
) -> __in_out_result_ef91 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_893f(__result, __first, n);
    __in_out_result_ef91 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2f5f(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __result: *mut *mut unique_ptr_V8ConsoleMessage,
) -> __in_out_result_06da {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_cff4(__result, __first, n);
    __in_out_result_06da { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_88b3(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __result: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_644b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_1aeb(__result, __first, n);
    __in_out_result_644b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d6a9(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __result: *mut *mut vector_DeserializationUnit,
) -> __in_out_result_f9b0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_9038(__result, __first, n);
    __in_out_result_f9b0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_u8_u8(
    __first: *mut u8,
    __last: *mut u8,
    __result: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_u8_u8(__result, __first, n);
    __in_out_result_u8_ptr_u8_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_u32_u32(
    __first: *mut u32,
    __last: *mut u32,
    __result: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_u32_u32(__result, __first, n);
    __in_out_result_u32_ptr_u32_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_usize_ptr_usize_ptr(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __result: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_usize_ptr_usize_ptr(__result, __first, n);
    __in_out_result_usize_ptr_ptr_usize_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_usize_usize(
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_usize_usize(__result, __first, n);
    __in_out_result_usize_ptr_usize_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_49062(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __result: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_8170d(
        __result, __first, n,
    );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_76a4(
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
    __result: *mut CpuProfileDeoptFrame,
) -> __in_out_result_f830 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a8f3(__result, __first, n);
    __in_out_result_f830 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_AddressRegion_AddressRegion(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __result: *mut AddressRegion,
) -> __in_out_result_0c40 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_AddressRegion_AddressRegion(__result, __first, n);
    __in_out_result_0c40 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_75a1(
    __first: *mut AllocationCounter_AllocationObserverCounter,
    __last: *mut AllocationCounter_AllocationObserverCounter,
    __result: *mut AllocationCounter_AllocationObserverCounter,
) -> __in_out_result_0264 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_c46c(__result, __first, n);
    __in_out_result_0264 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Cluster_ptr_Cluster_ptr(
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __result: *mut *mut Cluster,
) -> __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Cluster_ptr_Cluster_ptr(__result, __first, n);
    __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2ad7(
    __first: *mut ContinuationRecord,
    __last: *mut ContinuationRecord,
    __result: *mut ContinuationRecord,
) -> __in_out_result_f707 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_5637(__result, __first, n);
    __in_out_result_f707 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SampleInfo_ptr_SampleInfo_ptr(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __result: *mut *mut CpuProfile_SampleInfo,
) -> __in_out_result_d0bc {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SampleInfo_ptr_SampleInfo_ptr(__result, __first, n);
    __in_out_result_d0bc { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3143(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __result: *mut *mut DeoptimizationLiteral,
) -> __in_out_result_40ad {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_5c95(__result, __first, n);
    __in_out_result_40ad { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Flag_Flag(
    __first: *mut Flag,
    __last: *mut Flag,
    __result: *mut Flag,
) -> __in_out_result_Flag_ptr_Flag_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Flag_Flag(__result, __first, n);
    __in_out_result_Flag_ptr_Flag_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_25d2(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __result: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> __in_out_result_fc06 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_5782(__result, __first, n);
    __in_out_result_fc06 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5c31(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __result: *mut *mut Handle_TrustedObject,
) -> __in_out_result_b88b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a952(__result, __first, n);
    __in_out_result_b88b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_HeapEntry_ptr_HeapEntry_ptr(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) -> __in_out_result_9b12 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_HeapEntry_ptr_HeapEntry_ptr(__result, __first, n);
    __in_out_result_9b12 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_c74a(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __result: *mut *mut HeapGraphEdge,
) -> __in_out_result_e4d9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_b594(__result, __first, n);
    __in_out_result_e4d9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_849a(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __result: *mut *mut HeapObjectAllocationTracker,
) -> __in_out_result_efff {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6736(__result, __first, n);
    __in_out_result_efff { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_EntryInfo_EntryInfo(
    __first: *mut HeapObjectsMap_EntryInfo,
    __last: *mut HeapObjectsMap_EntryInfo,
    __result: *mut HeapObjectsMap_EntryInfo,
) -> __in_out_result_EntryInfo_ptr_EntryInfo_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_EntryInfo_EntryInfo(__result, __first, n);
    __in_out_result_EntryInfo_ptr_EntryInfo_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_LargePage_ptr_LargePage_ptr(
    __first: *mut *mut LargePage,
    __last: *mut *mut LargePage,
    __result: *mut *mut LargePage,
) -> __in_out_result_f698 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_LargePage_ptr_LargePage_ptr(__result, __first, n);
    __in_out_result_f698 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Job_ptr_Job_ptr(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __result: *mut *mut LazyCompileDispatcher_Job,
) -> __in_out_result_Job_ptr_ptr_Job_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Job_ptr_Job_ptr(__result, __first, n);
    __in_out_result_Job_ptr_ptr_Job_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2247(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __result: *mut *mut LogEventListener,
) -> __in_out_result_29bb {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f8b0(__result, __first, n);
    __in_out_result_29bb { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_e7bd(
    __first: *mut MachineRepresentation,
    __last: *mut MachineRepresentation,
    __result: *mut MachineRepresentation,
) -> __in_out_result_f99d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_75a7(__result, __first, n);
    __in_out_result_f99d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_MutablePage_ptr_MutablePage_ptr(
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __result: *mut *mut MutablePage,
) -> __in_out_result_05c8 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MutablePage_ptr_MutablePage_ptr(__result, __first, n);
    __in_out_result_05c8 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4add(
    __first: *const *mut MutablePage,
    __last: *const *mut MutablePage,
    __result: *mut *mut MutablePage,
) -> __in_out_result_dcc9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MutablePage_ptr_a498(__result, __first, n);
    __in_out_result_dcc9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_NormalPage_ptr_NormalPage_ptr(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __result: *mut *mut NormalPage,
) -> __in_out_result_683b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_NormalPage_ptr_NormalPage_ptr(__result, __first, n);
    __in_out_result_683b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_016c(
    __first: *const *mut ReadOnlyPage,
    __last: *const *mut ReadOnlyPage,
    __result: *mut *mut ReadOnlyPage,
) -> __in_out_result_1e5b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ReadOnlyPage_ptr_0e45(__result, __first, n);
    __in_out_result_1e5b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_a937(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __result: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> __in_out_result_3a21 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_c807(__result, __first, n);
    __in_out_result_3a21 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Tagged_Context_Tagged_Context(
    __first: *mut Tagged_Context,
    __last: *mut Tagged_Context,
    __result: *mut Tagged_Context,
) -> __in_out_result_e258 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Tagged_Context_Tagged_Context(__result, __first, n);
    __in_out_result_e258 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_e00c(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __result: *mut Tagged_HeapObject,
) -> __in_out_result_1bf5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_cca8(__result, __first, n);
    __in_out_result_1bf5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6a38(
    __first: *mut Tagged_NativeContext,
    __last: *mut Tagged_NativeContext,
    __result: *mut Tagged_NativeContext,
) -> __in_out_result_c403 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f856(__result, __first, n);
    __in_out_result_c403 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2dbd(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __result: *mut *mut *mut TurbofanCompilationJob,
) -> __in_out_result_982e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_0ea6(__result, __first, n);
    __in_out_result_982e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_643b(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __result: *mut *mut TurbofanCompilationJob,
) -> __in_out_result_deec {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_6881(__result, __first, n);
    __in_out_result_deec { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Zone_ptr_Zone_ptr(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __result: *mut *mut Zone,
) -> __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Zone_ptr_Zone_ptr(__result, __first, n);
    __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_a074(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __result: *mut *mut *mut BasicBlock,
) -> __in_out_result_217f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_7618(__result, __first, n);
    __in_out_result_217f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9030(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> __in_out_result_3ef7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_0b7c(__result, __first, n);
    __in_out_result_3ef7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_cd28(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> __in_out_result_f82d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_22f4(__result, __first, n);
    __in_out_result_f82d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_a887(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> __in_out_result_a75f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_66b2(__result, __first, n);
    __in_out_result_a75f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_CaseInfo_CaseInfo(
    __first: *mut CaseInfo,
    __last: *mut CaseInfo,
    __result: *mut CaseInfo,
) -> __in_out_result_CaseInfo_ptr_CaseInfo_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CaseInfo_CaseInfo(__result, __first, n);
    __in_out_result_CaseInfo_ptr_CaseInfo_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3cb7(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __result: *mut *mut ControlEquivalence_DFSStackEntry,
) -> __in_out_result_4ed0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_edbb(__result, __first, n);
    __in_out_result_4ed0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_7a3d(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __result: *mut *mut *mut DeoptimizationExit,
) -> __in_out_result_7934 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_8d71(__result, __first, n);
    __in_out_result_7934 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_ac80d(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __result: *mut *mut EffectGraphReducer_NodeState,
) -> __in_out_result_4c46 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_d1ebc(
        __result, __first, n,
    );
    __in_out_result_4c46 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_4cf62(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __result: *mut *mut GraphReducer_NodeState,
) -> __in_out_result_ab66 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_2ec75(
        __result, __first, n,
    );
    __in_out_result_ab66 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Instruction_ptr_Instruction_ptr(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __result: *mut *mut Instruction,
) -> __in_out_result_eae9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Instruction_ptr_Instruction_ptr(__result, __first, n);
    __in_out_result_eae9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_7f26(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_b536(__result, __first, n);
    __in_out_result_6091 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_MoveOperands_ptr_059b(
    __first: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __result: *mut *mut MoveOperands,
) -> __in_out_result_542a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_MoveOperands_ptr_f84d(__result, __first, n);
    __in_out_result_542a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __result: *mut *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Node_ptr_ptr_Node_ptr_ptr(__result, __first, n);
    __in_out_result_Node_ptr_ptr_ptr_9dcd { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_f81d7(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_3f422(
        __result, __first, n,
    );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Node_ptr_Node_ptr(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Node_ptr_const_Node_ptr(__result, __first, n);
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ObjectData_ptr_ObjectData_ptr(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __result: *mut *mut ObjectData,
) -> __in_out_result_e3ab {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ObjectData_ptr_ObjectData_ptr(__result, __first, n);
    __in_out_result_e3ab { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_f7ff7(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __result: *mut *mut RepresentationSelector_NodeState,
) -> __in_out_result_4353 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_81ca7(
        __result, __first, n,
    );
    __in_out_result_4353 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_RpoNumber_ptr_RpoNumber_ptr(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __result: *mut *mut RpoNumber,
) -> __in_out_result_3625 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_RpoNumber_ptr_RpoNumber_ptr(__result, __first, n);
    __in_out_result_3625 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_UseInterval_UseInterval(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __result: *mut UseInterval,
) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_UseInterval_UseInterval(__result, __first, n);
    __in_out_result_UseInterval_ptr_UseInterval_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_UsePosition_ptr_UsePosition_ptr(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __result: *mut *mut UsePosition,
) -> __in_out_result_d0de {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_UsePosition_ptr_UsePosition_ptr(__result, __first, n);
    __in_out_result_d0de { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Block_ptr_Block_ptr(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Block_ptr_Block_ptr(__result, __first, n);
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_OpIndex_ptr_OpIndex_ptr(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __result: *mut *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_OpIndex_ptr_OpIndex_ptr(__result, __first, n);
    __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_OpIndex_OpIndex(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __result: *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_OpIndex_OpIndex(__result, __first, n);
    __in_out_result_OpIndex_ptr_OpIndex_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_f4ee(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __result: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __in_out_result_2e9b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_8c1b(__result, __first, n);
    __in_out_result_2e9b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_2e83(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __in_out_result_94b5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_3b04(__result, __first, n);
    __in_out_result_94b5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_a497(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __in_out_result_c155 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_442f(__result, __first, n);
    __in_out_result_c155 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_4243(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __in_out_result_e962 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_757b(__result, __first, n);
    __in_out_result_e962 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_b5df(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __in_out_result_68b3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_8c09(__result, __first, n);
    __in_out_result_68b3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_d5f3(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __in_out_result_f59a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_4dea(__result, __first, n);
    __in_out_result_f59a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_8ac4(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __in_out_result_0ea0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_3ee4(__result, __first, n);
    __in_out_result_0ea0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_2e17(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __result: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __in_out_result_a235 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_c683(__result, __first, n);
    __in_out_result_a235 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_f066(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __in_out_result_8d5c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_b4ab(__result, __first, n);
    __in_out_result_8d5c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_4785(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __result: *mut *mut FieldValuesTable_SnapshotData,
) -> __in_out_result_f5a7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_8157(__result, __first, n);
    __in_out_result_f5a7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SnapshotData_ptr_20b5(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __in_out_result_535d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SnapshotData_ptr_6ef7(__result, __first, n);
    __in_out_result_535d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d1f7(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> __in_out_result_b64d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ef19(__result, __first, n);
    __in_out_result_b64d { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_bf5a(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> __in_out_result_2efa {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_e169(__result, __first, n);
    __in_out_result_2efa { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_c48a(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> __in_out_result_a4b9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f970(__result, __first, n);
    __in_out_result_a4b9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6e32(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> __in_out_result_026b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2dd8(__result, __first, n);
    __in_out_result_026b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_9ca1(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> __in_out_result_3ffb {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_e8f5(__result, __first, n);
    __in_out_result_3ffb { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_e209(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> __in_out_result_2a09 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_c74b(__result, __first, n);
    __in_out_result_2a09 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_e3bf(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __result: *mut *mut SnapshotTableEntry_9c35,
) -> __in_out_result_a148 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fc47(__result, __first, n);
    __in_out_result_a148 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_a25e(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> __in_out_result_e9af {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f24f(__result, __first, n);
    __in_out_result_e9af { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_51dc(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> __in_out_result_6eed {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_cc6c(__result, __first, n);
    __in_out_result_6eed { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_06e1(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> __in_out_result_7d22 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_33d4(__result, __first, n);
    __in_out_result_7d22 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_c7d2(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> __in_out_result_9723 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_c5df(__result, __first, n);
    __in_out_result_9723 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Case_Case(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __result: *mut SwitchOp_Case,
) -> __in_out_result_Case_ptr_Case_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Case_Case(__result, __first, n);
    __in_out_result_Case_ptr_Case_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ShuffleWindow_ShuffleWindow(
    __first: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __last: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __result: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> __in_out_result_62d3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ShuffleWindow_ShuffleWindow(__result, __first, n);
    __in_out_result_62d3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_49b3(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> __in_out_result_215e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_c041(__result, __first, n);
    __in_out_result_215e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_BasicBlock_ptr_BasicBlock_ptr(
    __first: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __last: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __result: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> __in_out_result_bbb5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BasicBlock_ptr_BasicBlock_ptr(__result, __first, n);
    __in_out_result_bbb5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ff6a(
    __first: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __last: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __result: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> __in_out_result_0651 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BasicBlock_ptr_d09f(__result, __first, n);
    __in_out_result_0651 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_f263(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __result: *mut *mut *mut LoopEffects,
) -> __in_out_result_2319 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_db3c(__result, __first, n);
    __in_out_result_2319 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5fb0(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> __in_out_result_d65c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_f2ce(__result, __first, n);
    __in_out_result_d65c { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_58_b2251(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    __result: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_fbeea(
        __result, __first, n,
    );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SpillSlotInfo_SpillSlotInfo(
    __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __result: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> __in_out_result_4fa3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SpillSlotInfo_SpillSlotInfo(__result, __first, n);
    __in_out_result_4fa3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Variable_ptr_Variable_ptr(
    __first: *const *mut SubgraphBase_3fd1_Variable,
    __last: *const *mut SubgraphBase_3fd1_Variable,
    __result: *mut *mut SubgraphBase_3fd1_Variable,
) -> __in_out_result_8d39 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Variable_ptr_const_Variable_ptr(__result, __first, n);
    __in_out_result_8d39 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Tree_ptr_Tree_ptr(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __result: *mut *mut Tree,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Tree_ptr_Tree_ptr(__result, __first, n);
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_CallTarget_CallTarget(
    __first: *mut CallTarget,
    __last: *mut CallTarget,
    __result: *mut CallTarget,
) -> __in_out_result_CallTarget_ptr_CallTarget_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CallTarget_CallTarget(__result, __first, n);
    __in_out_result_CallTarget_ptr_CallTarget_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Value_Value(
    __first: *mut DebugSideTable_Entry_Value,
    __last: *mut DebugSideTable_Entry_Value,
    __result: *mut DebugSideTable_Entry_Value,
) -> __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Value_Value(__result, __first, n);
    __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_LiftoffVarState_LiftoffVarState(
    __first: *mut LiftoffVarState,
    __last: *mut LiftoffVarState,
    __result: *mut LiftoffVarState,
) -> __in_out_result_654a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_LiftoffVarState_LiftoffVarState(__result, __first, n);
    __in_out_result_654a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_WasmCode_ptr_WasmCode_ptr(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __result: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmCode_ptr_WasmCode_ptr(__result, __first, n);
    __in_out_result_WasmCode_ptr_ptr_36d3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_92b1(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __result: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a620(__result, __first, n);
    __in_out_result_4fb4 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_WasmExport_WasmExport(
    __first: *mut WasmExport,
    __last: *mut WasmExport,
    __result: *mut WasmExport,
) -> __in_out_result_WasmExport_ptr_WasmExport_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmExport_WasmExport(__result, __first, n);
    __in_out_result_WasmExport_ptr_WasmExport_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Sampler_ptr_Sampler_ptr(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __result: *mut *mut Sampler,
) -> __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Sampler_ptr_Sampler_ptr(__result, __first, n);
    __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_58_00590(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __result: *mut *mut State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_d7d35(
        __result, __first, n,
    );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_CachedScript_ptr_db06(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> __in_out_result_391a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CachedScript_ptr_f888(__result, __first, n);
    __in_out_result_391a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_f541(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __result: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> __in_out_result_d17a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a0d9(__result, __first, n);
    __in_out_result_d17a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_fn_fn(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) -> __in_out_result_fn_ptr_fn_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fn_fn(__result, __first, n);
    __in_out_result_fn_ptr_fn_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_fn_fn(
    __first: *const Option<unsafe fn(*mut Isolate)>,
    __last: *const Option<unsafe fn(*mut Isolate)>,
    __result: *mut Option<unsafe fn(*mut Isolate)>,
) -> __in_out_result_const_fn_ptr_fn_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_fn_const_fn(__result, __first, n);
    __in_out_result_const_fn_ptr_fn_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_68_404c9(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    mut __result: *mut *mut Formatter_State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_0b7a2(
        __result, __first, n,
    );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_u16_u16(
    __first: *mut u16,
    __last: *mut u16,
    mut __result: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_u16_u16(__result, __first, n);
    __in_out_result_u16_ptr_u16_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_const_usize_usize(
    __first: *const usize,
    __last: *const usize,
    mut __result: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_usize_const_usize(__result, __first, n);
    __in_out_result_const_usize_ptr_usize_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_BasePage_ptr_BasePage_ptr(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    mut __result: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_BasePage_ptr_BasePage_ptr(__result, __first, n);
    __in_out_result_BasePage_ptr_ptr_b9d9 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_f64_f64(
    __first: *mut f64,
    __last: *mut f64,
    mut __result: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_f64_f64(__result, __first, n);
    __in_out_result_f64_ptr_f64_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_f32_f32(
    __first: *mut f32,
    __last: *mut f32,
    mut __result: *mut f32,
) -> __in_out_result_f32_ptr_f32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_f32_f32(__result, __first, n);
    __in_out_result_f32_ptr_f32_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_i32_ptr_i32_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    mut __result: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_i32_ptr_i32_ptr(__result, __first, n);
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_i32_i32(
    __first: *mut i32,
    __last: *mut i32,
    mut __result: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_i32_i32(__result, __first, n);
    __in_out_result_i32_ptr_i32_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl___state_i8_ptr___state_i8_ptr(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    mut __result: *mut *mut __state_i8,
) -> __in_out_result_c4be {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove___state_i8_ptr___state_i8_ptr(__result, __first, n);
    __in_out_result_c4be { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_7e4f(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    mut __result: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> __in_out_result_16f0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_9c5a(__result, __first, n);
    __in_out_result_16f0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_4af7(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    mut __result: *mut *mut pair_i32_V8StackTraceId,
) -> __in_out_result_d8d4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_a603(__result, __first, n);
    __in_out_result_d8d4 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_0de2(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    mut __result: *mut *mut pair_usize_usize,
) -> __in_out_result_947e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_4aec(__result, __first, n);
    __in_out_result_947e { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_b346(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    mut __result: *mut *mut pair_Tagged_String__i32,
) -> __in_out_result_e60d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_bb57(__result, __first, n);
    __in_out_result_e60d { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_6775(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    mut __result: *mut *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_80c2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_1bcc(__result, __first, n);
    __in_out_result_80c2 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_a3e9(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    mut __result: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_82af {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_9b32(__result, __first, n);
    __in_out_result_82af { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_111d(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    mut __result: *mut *mut unique_ptr_IdleTask,
) -> __in_out_result_99ce {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_affd(__result, __first, n);
    __in_out_result_99ce { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_4055(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    mut __result: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_001b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_fcc3(__result, __first, n);
    __in_out_result_001b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_33a5(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    mut __result: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> __in_out_result_67e9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_f1ed(__result, __first, n);
    __in_out_result_67e9 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3509(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    mut __result: *mut *mut unique_ptr_DelayedEventBase,
) -> __in_out_result_ef91 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_893f(__result, __first, n);
    __in_out_result_ef91 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3e55(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    mut __result: *mut *mut unique_ptr_V8ConsoleMessage,
) -> __in_out_result_06da {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_cff4(__result, __first, n);
    __in_out_result_06da { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_f19e(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    mut __result: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_644b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_1aeb(__result, __first, n);
    __in_out_result_644b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_9f50(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    mut __result: *mut *mut vector_DeserializationUnit,
) -> __in_out_result_f9b0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_9038(__result, __first, n);
    __in_out_result_f9b0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_u8_u8(
    __first: *mut u8,
    __last: *mut u8,
    mut __result: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_u8_u8(__result, __first, n);
    __in_out_result_u8_ptr_u8_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_u32_u32(
    __first: *mut u32,
    __last: *mut u32,
    mut __result: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_u32_u32(__result, __first, n);
    __in_out_result_u32_ptr_u32_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_usize_ptr_usize_ptr(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    mut __result: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_usize_ptr_usize_ptr(__result, __first, n);
    __in_out_result_usize_ptr_ptr_usize_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_usize_usize(
    __first: *mut usize,
    __last: *mut usize,
    mut __result: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_usize_usize(__result, __first, n);
    __in_out_result_usize_ptr_usize_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_68_01626(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    mut __result: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_8170d(
        __result, __first, n,
    );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_1d80(
    __first: *mut Isolate_UseCounterFeature,
    __last: *mut Isolate_UseCounterFeature,
    mut __result: *mut Isolate_UseCounterFeature,
) -> __in_out_result_0344 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_3ea4(__result, __first, n);
    __in_out_result_0344 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_AddressRegion_AddressRegion(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    mut __result: *mut AddressRegion,
) -> __in_out_result_0c40 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_AddressRegion_AddressRegion(__result, __first, n);
    __in_out_result_0c40 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Vector_const_u8_Vector_const_u8(
    __first: *mut Vector_const_u8,
    __last: *mut Vector_const_u8,
    mut __result: *mut Vector_const_u8,
) -> __in_out_result_2e7b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Vector_const_u8_Vector_const_u8(__result, __first, n);
    __in_out_result_2e7b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SampleInfo_ptr_SampleInfo_ptr(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    mut __result: *mut *mut CpuProfile_SampleInfo,
) -> __in_out_result_d0bc {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SampleInfo_ptr_SampleInfo_ptr(__result, __first, n);
    __in_out_result_d0bc { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3808(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    mut __result: *mut *mut DeoptimizationLiteral,
) -> __in_out_result_40ad {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_5c95(__result, __first, n);
    __in_out_result_40ad { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_7f45(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    mut __result: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> __in_out_result_fc06 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_5782(__result, __first, n);
    __in_out_result_fc06 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_f96d(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    mut __result: *mut *mut Handle_TrustedObject,
) -> __in_out_result_b88b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_a952(__result, __first, n);
    __in_out_result_b88b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_HeapEntry_ptr_HeapEntry_ptr(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    mut __result: *mut *mut HeapEntry,
) -> __in_out_result_9b12 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_HeapEntry_ptr_HeapEntry_ptr(__result, __first, n);
    __in_out_result_9b12 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_ed4f(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    mut __result: *mut *mut HeapGraphEdge,
) -> __in_out_result_e4d9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_b594(__result, __first, n);
    __in_out_result_e4d9 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_2376(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    mut __result: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> __in_out_result_3a21 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_c807(__result, __first, n);
    __in_out_result_3a21 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3dea(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    mut __result: *mut Tagged_HeapObject,
) -> __in_out_result_1bf5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_cca8(__result, __first, n);
    __in_out_result_1bf5 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_e63d(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    mut __result: *mut *mut *mut TurbofanCompilationJob,
) -> __in_out_result_982e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_0ea6(__result, __first, n);
    __in_out_result_982e { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_b190(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    mut __result: *mut *mut TurbofanCompilationJob,
) -> __in_out_result_deec {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_6881(__result, __first, n);
    __in_out_result_deec { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_82ac(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    mut __result: *mut *mut *mut BasicBlock,
) -> __in_out_result_217f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_7618(__result, __first, n);
    __in_out_result_217f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_0ff9(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    mut __result: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> __in_out_result_3ef7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_0b7c(__result, __first, n);
    __in_out_result_3ef7 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_87db(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    mut __result: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> __in_out_result_f82d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_22f4(__result, __first, n);
    __in_out_result_f82d { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_39b7(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    mut __result: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> __in_out_result_a75f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_66b2(__result, __first, n);
    __in_out_result_a75f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_CaseInfo_CaseInfo(
    __first: *mut CaseInfo,
    __last: *mut CaseInfo,
    mut __result: *mut CaseInfo,
) -> __in_out_result_CaseInfo_ptr_CaseInfo_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_CaseInfo_CaseInfo(__result, __first, n);
    __in_out_result_CaseInfo_ptr_CaseInfo_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_0c24(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    mut __result: *mut *mut ControlEquivalence_DFSStackEntry,
) -> __in_out_result_4ed0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_edbb(__result, __first, n);
    __in_out_result_4ed0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_5f3c(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    mut __result: *mut *mut *mut DeoptimizationExit,
) -> __in_out_result_7934 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_8d71(__result, __first, n);
    __in_out_result_7934 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_1bf77(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    mut __result: *mut *mut EffectGraphReducer_NodeState,
) -> __in_out_result_4c46 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_d1ebc(
        __result, __first, n,
    );
    __in_out_result_4c46 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_8c072(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    mut __result: *mut *mut GraphReducer_NodeState,
) -> __in_out_result_ab66 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_2ec75(
        __result, __first, n,
    );
    __in_out_result_ab66 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Instruction_ptr_Instruction_ptr(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    mut __result: *mut *mut Instruction,
) -> __in_out_result_eae9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Instruction_ptr_Instruction_ptr(__result, __first, n);
    __in_out_result_eae9 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_4b38(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    mut __result: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_b536(__result, __first, n);
    __in_out_result_6091 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    mut __result: *mut *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Node_ptr_ptr_Node_ptr_ptr(__result, __first, n);
    __in_out_result_Node_ptr_ptr_ptr_9dcd { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_a5be6(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    mut __result: *mut *mut RepresentationSelector_NodeState,
) -> __in_out_result_4353 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_81ca7(
        __result, __first, n,
    );
    __in_out_result_4353 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_RpoNumber_ptr_RpoNumber_ptr(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    mut __result: *mut *mut RpoNumber,
) -> __in_out_result_3625 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_RpoNumber_ptr_RpoNumber_ptr(__result, __first, n);
    __in_out_result_3625 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_UseInterval_UseInterval(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    mut __result: *mut UseInterval,
) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_UseInterval_UseInterval(__result, __first, n);
    __in_out_result_UseInterval_ptr_UseInterval_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_UsePosition_ptr_UsePosition_ptr(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    mut __result: *mut *mut UsePosition,
) -> __in_out_result_d0de {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_UsePosition_ptr_UsePosition_ptr(__result, __first, n);
    __in_out_result_d0de { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_OpIndex_ptr_OpIndex_ptr(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    mut __result: *mut *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_OpIndex_ptr_OpIndex_ptr(__result, __first, n);
    __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_OpIndex_OpIndex(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    mut __result: *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_OpIndex_OpIndex(__result, __first, n);
    __in_out_result_OpIndex_ptr_OpIndex_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_57e4(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    mut __result: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __in_out_result_2e9b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_8c1b(__result, __first, n);
    __in_out_result_2e9b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_14ef(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    mut __result: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __in_out_result_94b5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_3b04(__result, __first, n);
    __in_out_result_94b5 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_1404(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    mut __result: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __in_out_result_c155 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_442f(__result, __first, n);
    __in_out_result_c155 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_90f6(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    mut __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __in_out_result_e962 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_757b(__result, __first, n);
    __in_out_result_e962 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_9954(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    mut __result: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __in_out_result_68b3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_8c09(__result, __first, n);
    __in_out_result_68b3 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_096e(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    mut __result: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __in_out_result_f59a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_4dea(__result, __first, n);
    __in_out_result_f59a { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_d315(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    mut __result: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __in_out_result_0ea0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_3ee4(__result, __first, n);
    __in_out_result_0ea0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_c3f4(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    mut __result: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __in_out_result_a235 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_c683(__result, __first, n);
    __in_out_result_a235 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_2f9f(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    mut __result: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __in_out_result_8d5c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_b4ab(__result, __first, n);
    __in_out_result_8d5c { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_d292(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    mut __result: *mut *mut FieldValuesTable_SnapshotData,
) -> __in_out_result_f5a7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_8157(__result, __first, n);
    __in_out_result_f5a7 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SnapshotData_ptr_e4b7(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    mut __result: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __in_out_result_535d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SnapshotData_ptr_6ef7(__result, __first, n);
    __in_out_result_535d { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_9c6b(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> __in_out_result_b64d {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_ef19(__result, __first, n);
    __in_out_result_b64d { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3546(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> __in_out_result_2efa {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_e169(__result, __first, n);
    __in_out_result_2efa { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_bc12(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> __in_out_result_a4b9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_f970(__result, __first, n);
    __in_out_result_a4b9 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_e810(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    mut __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> __in_out_result_026b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_2dd8(__result, __first, n);
    __in_out_result_026b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_5f48(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    mut __result: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> __in_out_result_3ffb {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_e8f5(__result, __first, n);
    __in_out_result_3ffb { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_f5cc(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    mut __result: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> __in_out_result_2a09 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_c74b(__result, __first, n);
    __in_out_result_2a09 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_7c62(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    mut __result: *mut *mut SnapshotTableEntry_9c35,
) -> __in_out_result_a148 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_fc47(__result, __first, n);
    __in_out_result_a148 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_eebd(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> __in_out_result_e9af {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_f24f(__result, __first, n);
    __in_out_result_e9af { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_99a0(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> __in_out_result_6eed {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_cc6c(__result, __first, n);
    __in_out_result_6eed { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_8d5a(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    mut __result: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> __in_out_result_7d22 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_33d4(__result, __first, n);
    __in_out_result_7d22 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_bc1e(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    mut __result: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> __in_out_result_9723 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_c5df(__result, __first, n);
    __in_out_result_9723 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Case_Case(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    mut __result: *mut SwitchOp_Case,
) -> __in_out_result_Case_ptr_Case_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Case_Case(__result, __first, n);
    __in_out_result_Case_ptr_Case_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_3ca9(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    mut __result: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> __in_out_result_215e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_c041(__result, __first, n);
    __in_out_result_215e { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_47be(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    mut __result: *mut *mut *mut LoopEffects,
) -> __in_out_result_2319 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_db3c(__result, __first, n);
    __in_out_result_2319 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_d4bc(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    mut __result: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> __in_out_result_d65c {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_f2ce(__result, __first, n);
    __in_out_result_d65c { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_68_6fcf6(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    mut __result: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_fbeea(
        __result, __first, n,
    );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_ValueNode_ptr_ValueNode_ptr(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    mut __result: *mut *mut ValueNode,
) -> __in_out_result_23f2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_ValueNode_ptr_ValueNode_ptr(__result, __first, n);
    __in_out_result_23f2 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Interval_Interval(
    __first: *mut Interval,
    __last: *mut Interval,
    mut __result: *mut Interval,
) -> __in_out_result_Interval_ptr_Interval_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Interval_Interval(__result, __first, n);
    __in_out_result_Interval_ptr_Interval_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Tree_ptr_Tree_ptr(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    mut __result: *mut *mut Tree,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Tree_ptr_Tree_ptr(__result, __first, n);
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_ValueType_ValueType(
    __first: *mut ValueType,
    __last: *mut ValueType,
    mut __result: *mut ValueType,
) -> __in_out_result_ValueType_ptr_ValueType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_ValueType_ValueType(__result, __first, n);
    __in_out_result_ValueType_ptr_ValueType_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_WasmCode_ptr_WasmCode_ptr(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    mut __result: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_WasmCode_ptr_WasmCode_ptr(__result, __first, n);
    __in_out_result_WasmCode_ptr_ptr_36d3 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_2dc8(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    mut __result: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_a620(__result, __first, n);
    __in_out_result_4fb4 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_WasmExport_WasmExport(
    __first: *mut WasmExport,
    __last: *mut WasmExport,
    mut __result: *mut WasmExport,
) -> __in_out_result_WasmExport_ptr_WasmExport_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_WasmExport_WasmExport(__result, __first, n);
    __in_out_result_WasmExport_ptr_WasmExport_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __Cr___copy_backward_trivial_impl_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_68_6cb80(
    __first: *mut *mut State,
    __last: *mut *mut State,
    mut __result: *mut *mut State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_d7d35(
        __result, __first, n,
    );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_CachedScript_ptr_d1f8(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    mut __result: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> __in_out_result_391a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_CachedScript_ptr_f888(__result, __first, n);
    __in_out_result_391a { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4ca6(
    __first: *const usize,
    __last: *const usize,
    __out_first: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    let range = __unwrap_range_const_usize_ptr_const_usize_ptr(__first, __last);
    let result: __in_out_result_const_usize_ptr_usize_ptr = rt::zeroed!(__copy_backward_impl__ClassicAlgPolicy)
        .call_const_usize_usize_0(range.first, range.second, __unwrap_iter_usize_ptr_4586(__out_first));
    __in_out_result_const_usize_ptr_usize_ptr {
        __in_: __rewrap_range_const_usize_ptr_e00c(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_52c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cb86(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __out_first: *mut UseInterval,
) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
    let range = __unwrap_range_UseInterval_ptr_UseInterval_ptr(__first, __last);
    let result: __in_out_result_UseInterval_ptr_UseInterval_ptr = rt::zeroed!(__copy_backward_impl__ClassicAlgPolicy)
        .call_UseInterval_UseInterval_0(range.first, range.second, __unwrap_iter_UseInterval_ptr_d58f(__out_first));
    __in_out_result_UseInterval_ptr_UseInterval_ptr {
        __in_: __rewrap_range_UseInterval_ptr_0ce4(__first, result.__in_),
        __out_: __rewrap_iter_UseInterval_ptr_a10d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_91ef(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __out_first: *mut *mut UsePosition,
) -> __in_out_result_d0de {
    let range = __unwrap_range_e9bc(__first, __last);
    let result: __in_out_result_d0de = rt::zeroed!(__copy_backward_impl__ClassicAlgPolicy).call_UsePosition_ptr_c50c(
        range.first,
        range.second,
        __unwrap_iter_aae9(__out_first),
    );
    __in_out_result_d0de {
        __in_: __rewrap_range_b69d(__first, result.__in_),
        __out_: __rewrap_iter_3bf9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_dc66(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    __out_first: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    let range = __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_0c89b(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 = rt::zeroed!(
        __copy_backward_impl__ClassicAlgPolicy
    )
    .call_Node_ptr_Node_ptr_0(range.first, range.second, __unwrap_iter_Node_ptr_ptr_785f(__out_first));
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
        __in_: __rewrap_range_Node_ptr_ptr_1181(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_8471(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_62df(
    __first: *const i8,
    __last: *const i8,
    __out_first: *mut i8,
) -> __in_out_result_const_i8_ptr_i8_ptr {
    let range = __Cr___unwrap_range_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_35_9d398(__first, __last);
    let result: __in_out_result_const_i8_ptr_i8_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_i8_i8_0_i8_ptr_i8_ptr_i8_ptr_const_115_f3eef(
            range.first,
            range.second,
            __unwrap_iter_i8_ptr_c87f(__out_first),
        );
    __in_out_result_const_i8_ptr_i8_ptr {
        __in_: __rewrap_range_const_i8_ptr_3250(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_i8_ptr_65e7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9dee(
    __first: *const *const i8,
    __last: *const *const i8,
    __out_first: *mut *const i8,
) -> __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr {
    let range = __unwrap_range_const_i8_ptr_ptr_6af6(__first, __last);
    let result: __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr = rt::zeroed!(__copy_impl)
        .call_const_i8_ptr_const_i8_ptr_0(range.first, range.second, __unwrap_iter_i8_ptr_ptr_6b33(__out_first));
    __in_out_result_const_i8_ptr_ptr_i8_ptr_ptr {
        __in_: __rewrap_range_const_i8_ptr_ptr_66e7(__first, result.__in_),
        __out_: __rewrap_iter_i8_ptr_ptr_c78d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c0ae(
    __first: *const u16,
    __last: *const u16,
    __out_first: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
    let range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_1d9da(__first, __last);
    let result: __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 = rt::zeroed!(__copy_impl)
        .__Cr_call_const_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_115_5e56a(
            range.first,
            range.second,
            __unwrap_iter_u16_ptr_cd74(__out_first),
        );
    __Cr___in_out_result_const_u16_ptr_u16_ptr_6c530 {
        __in_: __rewrap_range_const_u16_ptr_de6c(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_6fdb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_23a1(
    __first: *const f64,
    __last: *const f64,
    __out_first: *mut f64,
) -> __in_out_result_const_f64_ptr_f64_ptr {
    let range = __unwrap_range_const_f64_ptr_const_f64_ptr(__first, __last);
    let result: __in_out_result_const_f64_ptr_f64_ptr = rt::zeroed!(__copy_impl).call_const_f64_f64_0(
        range.first,
        range.second,
        __unwrap_iter_f64_ptr_78d3(__out_first),
    );
    __in_out_result_const_f64_ptr_f64_ptr {
        __in_: __rewrap_range_const_f64_ptr_e33e(__first, result.__in_),
        __out_: __rewrap_iter_f64_ptr_f64_ptr_3aa2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8125(
    __first: *const f32,
    __last: *const f32,
    __out_first: *mut f32,
) -> __in_out_result_const_f32_ptr_f32_ptr {
    let range = __unwrap_range_const_f32_ptr_const_f32_ptr(__first, __last);
    let result: __in_out_result_const_f32_ptr_f32_ptr = rt::zeroed!(__copy_impl).call_const_f32_f32_0(
        range.first,
        range.second,
        __unwrap_iter_f32_ptr_c86e(__out_first),
    );
    __in_out_result_const_f32_ptr_f32_ptr {
        __in_: __rewrap_range_const_f32_ptr_517d(__first, result.__in_),
        __out_: __rewrap_iter_f32_ptr_f32_ptr_a995(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_80a9(
    __first: *const i32,
    __last: *const i32,
    __out_first: *mut i32,
) -> __in_out_result_const_i32_ptr_i32_ptr {
    let range = __unwrap_range_const_i32_ptr_const_i32_ptr(__first, __last);
    let result: __in_out_result_const_i32_ptr_i32_ptr = rt::zeroed!(__copy_impl).call_const_i32_i32_0(
        range.first,
        range.second,
        __unwrap_iter_i32_ptr_75bc(__out_first),
    );
    __in_out_result_const_i32_ptr_i32_ptr {
        __in_: __rewrap_range_const_i32_ptr_9f48(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a874(
    __first: *const csub_match,
    __last: *const csub_match,
    __out_first: *mut csub_match,
) -> __in_out_result_6390 {
    let range = __unwrap_range_f98d(__first, __last);
    let result: __in_out_result_6390 =
        rt::zeroed!(__copy_impl).call_9673(range.first, range.second, __unwrap_iter_csub_match_ptr_d205(__out_first));
    __in_out_result_6390 {
        __in_: __rewrap_range_6954(__first, result.__in_),
        __out_: __rewrap_iter_csub_match_ptr_395d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5d3e(
    __first: *const pair_i32_i32,
    __last: *const pair_i32_i32,
    __out_first: *mut pair_i32_i32,
) -> __in_out_result_d2dd {
    let range = __unwrap_range_4532(__first, __last);
    let result: __in_out_result_d2dd =
        rt::zeroed!(__copy_impl).call_2d91(range.first, range.second, __unwrap_iter_pair_i32_i32_ptr_af68(__out_first));
    __in_out_result_d2dd {
        __in_: __rewrap_range_a15f(__first, result.__in_),
        __out_: __rewrap_iter_pair_i32_i32_ptr_41ac(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_96e4(
    __first: *const pair_usize_const_i8_ptr,
    __last: *const pair_usize_const_i8_ptr,
    __out_first: *mut pair_usize_const_i8_ptr,
) -> __in_out_result_2b4f {
    let range = __unwrap_range_58b3(__first, __last);
    let result: __in_out_result_2b4f =
        rt::zeroed!(__copy_impl).call_741a(range.first, range.second, __unwrap_iter_ecb8(__out_first));
    __in_out_result_2b4f {
        __in_: __rewrap_range_3821(__first, result.__in_),
        __out_: __rewrap_iter_82e1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7c0b(
    __first: *const string,
    __last: *const string,
    __out_first: *mut string,
) -> __in_out_result_const_string_ptr_string_ptr {
    let range = __unwrap_range_const_string_ptr_d7c9(__first, __last);
    let result: __in_out_result_const_string_ptr_string_ptr = rt::zeroed!(__copy_impl).call_const_string_ptr_504a(
        range.first,
        range.second,
        __unwrap_iter_string_ptr_a0a5(__out_first),
    );
    __in_out_result_const_string_ptr_string_ptr {
        __in_: __rewrap_range_const_string_ptr_89a3(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_6f15(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6055(
    __first: *const vector_u8,
    __last: *const vector_u8,
    __out_first: *mut vector_u8,
) -> __in_out_result_67ed {
    let range = __unwrap_range_066b(__first, __last);
    let result: __in_out_result_67ed =
        rt::zeroed!(__copy_impl).call_9a38(range.first, range.second, __unwrap_iter_vector_u8_ptr_be19(__out_first));
    __in_out_result_67ed {
        __in_: __rewrap_range_3a3f(__first, result.__in_),
        __out_: __rewrap_iter_vector_u8_ptr_7515(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1770(
    __first: *const u8,
    __last: *const u8,
    __out_first: __wrap_iter_u8_ptr,
) -> __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
    let range = __unwrap_range_const_u8_ptr_const_u8_ptr(__first, __last);
    let result: __in_out_result_const_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_const_u8_u8_0(range.first, range.second, __unwrap_iter_0d20(__out_first));
    __in_out_result_const_u8_ptr___wrap_iter_u8_ptr {
        __in_: __rewrap_range_const_u8_ptr_5ee3(__first, result.__in_),
        __out_: __rewrap_iter_4211(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c7f7(
    __first: *const u8,
    __last: *const u8,
    __out_first: *mut u8,
) -> __in_out_result_const_u8_ptr_u8_ptr {
    let range = __unwrap_range_const_u8_ptr_const_u8_ptr(__first, __last);
    let result: __in_out_result_const_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_const_u8_u8_0(range.first, range.second, __unwrap_iter_u8_ptr_6b9a(__out_first));
    __in_out_result_const_u8_ptr_u8_ptr {
        __in_: __rewrap_range_const_u8_ptr_5ee3(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4730(
    __first: *const u8,
    __last: *const u8,
    __out_first: *mut u16,
) -> __in_out_result_const_u8_ptr_u16_ptr {
    let range = __unwrap_range_const_u8_ptr_const_u8_ptr(__first, __last);
    let result: __in_out_result_const_u8_ptr_u16_ptr = rt::zeroed!(__copy_impl).call_const_u8_ptr_eae5(
        range.first,
        range.second,
        __unwrap_iter_u16_ptr_e878(__out_first),
    );
    __in_out_result_const_u8_ptr_u16_ptr {
        __in_: __rewrap_range_const_u8_ptr_5ee3(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_246f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_90e1(
    __first: *const u32,
    __last: *const u32,
    __out_first: *mut u32,
) -> __in_out_result_const_u32_ptr_u32_ptr {
    let range = __unwrap_range_const_u32_ptr_const_u32_ptr(__first, __last);
    let result: __in_out_result_const_u32_ptr_u32_ptr = rt::zeroed!(__copy_impl).call_const_u32_u32_0(
        range.first,
        range.second,
        __unwrap_iter_u32_ptr_9efb(__out_first),
    );
    __in_out_result_const_u32_ptr_u32_ptr {
        __in_: __rewrap_range_const_u32_ptr_0b3e(__first, result.__in_),
        __out_: __rewrap_iter_u32_ptr_u32_ptr_7e41(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bb38(
    __first: *const usize,
    __last: *const usize,
    __out_first: *mut usize,
) -> __in_out_result_const_usize_ptr_usize_ptr {
    let range = __unwrap_range_const_usize_ptr_const_usize_ptr(__first, __last);
    let result: __in_out_result_const_usize_ptr_usize_ptr = rt::zeroed!(__copy_impl).call_const_usize_usize_0(
        range.first,
        range.second,
        __unwrap_iter_usize_ptr_4586(__out_first),
    );
    __in_out_result_const_usize_ptr_usize_ptr {
        __in_: __rewrap_range_const_usize_ptr_e00c(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_52c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bed8(
    __first: *const u16,
    __last: *const u16,
    __out_first: *mut u8,
) -> __in_out_result_const_u16_ptr_u8_ptr {
    let range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca(__first, __last);
    let result: __in_out_result_const_u16_ptr_u8_ptr = rt::zeroed!(__copy_impl).call_const_u16_ptr_dec5(
        range.first,
        range.second,
        __unwrap_iter_u8_ptr_6b9a(__out_first),
    );
    __in_out_result_const_u16_ptr_u8_ptr {
        __in_: __rewrap_range_const_u16_ptr_cc02(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_56d5(
    __first: *const u16,
    __last: *const u16,
    __out_first: *mut u16,
) -> __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
    let range = __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca(__first, __last);
    let result: __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a = rt::zeroed!(__copy_impl)
        .__Cr_call_const_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_115_001e8(
            range.first,
            range.second,
            __unwrap_iter_u16_ptr_e878(__out_first),
        );
    __Cr___in_out_result_const_u16_ptr_u16_ptr_2fa4a {
        __in_: __rewrap_range_const_u16_ptr_cc02(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_246f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ccd1(
    __first: *const AllocationProfile_Allocation,
    __last: *const AllocationProfile_Allocation,
    __out_first: *mut AllocationProfile_Allocation,
) -> __in_out_result_929c {
    let range = __unwrap_range_2c1e(__first, __last);
    let result: __in_out_result_929c = rt::zeroed!(__copy_impl).call_const_Allocation_Allocation_0(
        range.first,
        range.second,
        __unwrap_iter_Allocation_ptr_ffc3(__out_first),
    );
    __in_out_result_929c {
        __in_: __rewrap_range_3bc3(__first, result.__in_),
        __out_: __rewrap_iter_Allocation_ptr_f656(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3a58(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
    __out_first: *mut AllocationProfile_Sample,
) -> __in_out_result_const_Sample_ptr_Sample_ptr {
    let range = __unwrap_range_const_Sample_ptr_fb76(__first, __last);
    let result: __in_out_result_const_Sample_ptr_Sample_ptr = rt::zeroed!(__copy_impl).call_const_Sample_Sample_0(
        range.first,
        range.second,
        __unwrap_iter_Sample_ptr_ab8e(__out_first),
    );
    __in_out_result_const_Sample_ptr_Sample_ptr {
        __in_: __rewrap_range_const_Sample_ptr_288b(__first, result.__in_),
        __out_: __rewrap_iter_Sample_ptr_450b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_04aa(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
    __out_first: *mut CpuProfileDeoptFrame,
) -> __in_out_result_46bb {
    let range = __unwrap_range_a5d4(__first, __last);
    let result: __in_out_result_46bb =
        rt::zeroed!(__copy_impl).call_456e(range.first, range.second, __unwrap_iter_0376(__out_first));
    __in_out_result_46bb {
        __in_: __rewrap_range_6e29(__first, result.__in_),
        __out_: __rewrap_iter_6f99(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b0c5(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
    __out_first: *mut Isolate_UseCounterFeature,
) -> __in_out_result_fcc5 {
    let range = __unwrap_range_02bc(__first, __last);
    let result: __in_out_result_fcc5 =
        rt::zeroed!(__copy_impl).call_3d62(range.first, range.second, __unwrap_iter_86de(__out_first));
    __in_out_result_fcc5 {
        __in_: __rewrap_range_c59b(__first, result.__in_),
        __out_: __rewrap_iter_d1c4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d14a(
    __first: *const DiscriminatedUnion_f0d8,
    __last: *const DiscriminatedUnion_f0d8,
    __out_first: *mut DiscriminatedUnion_f0d8,
) -> __in_out_result_7cd5 {
    let range = __unwrap_range_0efd(__first, __last);
    let result: __in_out_result_7cd5 =
        rt::zeroed!(__copy_impl).call_2bee(range.first, range.second, __unwrap_iter_c1c3(__out_first));
    __in_out_result_7cd5 {
        __in_: __rewrap_range_5822(__first, result.__in_),
        __out_: __rewrap_iter_8baa(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f5f5(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
    __out_first: *mut CodeEntryAndPosition,
) -> __in_out_result_8b59 {
    let range = __unwrap_range_b16a(__first, __last);
    let result: __in_out_result_8b59 =
        rt::zeroed!(__copy_impl).call_c9bf(range.first, range.second, __unwrap_iter_06b2(__out_first));
    __in_out_result_8b59 {
        __in_: __rewrap_range_d8d6(__first, result.__in_),
        __out_: __rewrap_iter_15bf(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e6ad(
    __first: *const CoverageBlock,
    __last: *const CoverageBlock,
    __out_first: *mut CoverageBlock,
) -> __in_out_result_e004 {
    let range = __unwrap_range_0acb(__first, __last);
    let result: __in_out_result_e004 =
        rt::zeroed!(__copy_impl).call_7543(range.first, range.second, __unwrap_iter_0f5d(__out_first));
    __in_out_result_e004 {
        __in_: __rewrap_range_cfea(__first, result.__in_),
        __out_: __rewrap_iter_9ede(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_33a2(
    __first: *const DirectHandleUnchecked_JSMessageObject,
    __last: *const DirectHandleUnchecked_JSMessageObject,
    __out_first: *mut DirectHandleUnchecked_JSMessageObject,
) -> __in_out_result_cc7f {
    let range = __unwrap_range_8da9(__first, __last);
    let result: __in_out_result_cc7f =
        rt::zeroed!(__copy_impl).call_4b11(range.first, range.second, __unwrap_iter_68b3(__out_first));
    __in_out_result_cc7f {
        __in_: __rewrap_range_aef2(__first, result.__in_),
        __out_: __rewrap_iter_94b7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_905d(
    __first: *const DirectHandleUnchecked_SourceTextModule,
    __last: *const DirectHandleUnchecked_SourceTextModule,
    __out_first: *mut DirectHandleUnchecked_SourceTextModule,
) -> __in_out_result_76ca {
    let range = __unwrap_range_6c2d(__first, __last);
    let result: __in_out_result_76ca =
        rt::zeroed!(__copy_impl).call_10ad(range.first, range.second, __unwrap_iter_b7e1(__out_first));
    __in_out_result_76ca {
        __in_: __rewrap_range_4780(__first, result.__in_),
        __out_: __rewrap_iter_ff96(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_182e(
    __first: *const LocalUnchecked_Message,
    __last: *const LocalUnchecked_Message,
    __out_first: *mut LocalUnchecked_Message,
) -> __in_out_result_dfde {
    let range = __unwrap_range_9b1f(__first, __last);
    let result: __in_out_result_dfde =
        rt::zeroed!(__copy_impl).call_8132(range.first, range.second, __unwrap_iter_e98a(__out_first));
    __in_out_result_dfde {
        __in_: __rewrap_range_cb2a(__first, result.__in_),
        __out_: __rewrap_iter_9d3a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2b8c(
    __first: *const LocalUnchecked_Module,
    __last: *const LocalUnchecked_Module,
    __out_first: *mut LocalUnchecked_Module,
) -> __in_out_result_9387 {
    let range = __unwrap_range_ada3(__first, __last);
    let result: __in_out_result_9387 =
        rt::zeroed!(__copy_impl).call_586f(range.first, range.second, __unwrap_iter_90d9(__out_first));
    __in_out_result_9387 {
        __in_: __rewrap_range_0a24(__first, result.__in_),
        __out_: __rewrap_iter_f5a9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f60f(
    __first: *const MachineRepresentation,
    __last: *const MachineRepresentation,
    __out_first: *mut MachineRepresentation,
) -> __in_out_result_bc5e {
    let range = __unwrap_range_8d03(__first, __last);
    let result: __in_out_result_bc5e =
        rt::zeroed!(__copy_impl).call_342d(range.first, range.second, __unwrap_iter_6166(__out_first));
    __in_out_result_bc5e {
        __in_: __rewrap_range_dbe7(__first, result.__in_),
        __out_: __rewrap_iter_5a8f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5e8b(
    __first: *const MachineType,
    __last: *const MachineType,
    __out_first: *mut MachineType,
) -> __in_out_result_8b7a {
    let range = __unwrap_range_fdd1(__first, __last);
    let result: __in_out_result_8b7a = rt::zeroed!(__copy_impl).call_const_MachineType_MachineType_0(
        range.first,
        range.second,
        __unwrap_iter_MachineType_ptr_5dda(__out_first),
    );
    __in_out_result_8b7a {
        __in_: __rewrap_range_324e(__first, result.__in_),
        __out_: __rewrap_iter_MachineType_ptr_e2f1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e179(
    __first: *const PinnedObjectEntry,
    __last: *const PinnedObjectEntry,
    __out_first: *mut PinnedObjectEntry,
) -> __in_out_result_4858 {
    let range = __unwrap_range_4374(__first, __last);
    let result: __in_out_result_4858 =
        rt::zeroed!(__copy_impl).call_22ef(range.first, range.second, __unwrap_iter_9eed(__out_first));
    __in_out_result_4858 {
        __in_: __rewrap_range_a78c(__first, result.__in_),
        __out_: __rewrap_iter_062a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c06b(
    __first: *const SerializeEmbedderFieldsCallback,
    __last: *const SerializeEmbedderFieldsCallback,
    __out_first: *mut SerializeEmbedderFieldsCallback,
) -> __in_out_result_96db {
    let range = __unwrap_range_0b4f(__first, __last);
    let result: __in_out_result_96db =
        rt::zeroed!(__copy_impl).call_ee62(range.first, range.second, __unwrap_iter_6e8f(__out_first));
    __in_out_result_96db {
        __in_: __rewrap_range_0f68(__first, result.__in_),
        __out_: __rewrap_iter_623d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7f75(
    __first: *const Tagged_Context,
    __last: *const Tagged_Context,
    __out_first: *mut Tagged_Context,
) -> __in_out_result_2899 {
    let range = __unwrap_range_fa2d(__first, __last);
    let result: __in_out_result_2899 =
        rt::zeroed!(__copy_impl).call_aaa5(range.first, range.second, __unwrap_iter_b65f(__out_first));
    __in_out_result_2899 {
        __in_: __rewrap_range_acd6(__first, result.__in_),
        __out_: __rewrap_iter_bd01(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_cc1a(
    __first: *const CaseInfo,
    __last: *const CaseInfo,
    __out_first: *mut CaseInfo,
) -> __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr {
    let range = __unwrap_range_2450(__first, __last);
    let result: __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr = rt::zeroed!(__copy_impl)
        .call_const_CaseInfo_CaseInfo_0(range.first, range.second, __unwrap_iter_CaseInfo_ptr_b7ad(__out_first));
    __in_out_result_const_CaseInfo_ptr_CaseInfo_ptr {
        __in_: __rewrap_range_f1f0(__first, result.__in_),
        __out_: __rewrap_iter_CaseInfo_ptr_dc80(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5fb2(
    __first: *const Type,
    __last: *const Type,
    __out_first: *mut Type,
) -> __in_out_result_const_Type_ptr_Type_ptr {
    let range = __unwrap_range_const_Type_ptr_const_Type_ptr(__first, __last);
    let result: __in_out_result_const_Type_ptr_Type_ptr = rt::zeroed!(__copy_impl).call_const_Type_Type_0(
        range.first,
        range.second,
        __unwrap_iter_Type_ptr_739d(__out_first),
    );
    __in_out_result_const_Type_ptr_Type_ptr {
        __in_: __rewrap_range_const_Type_ptr_a100(__first, result.__in_),
        __out_: __rewrap_iter_Type_ptr_3316(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0fd6(
    __first: *mut *const Block,
    __last: *mut *const Block,
    __out_first: *mut *const Block,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
    let range = __Cr___unwrap_range_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_35_16141(__first, __last);
    let result: __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 = rt::zeroed!(__copy_impl)
        .call_const_Block_ptr_82e3(range.first, range.second, __unwrap_iter_Block_ptr_ptr_e8aa(__out_first));
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_6edb2 {
        __in_: __rewrap_range_Block_ptr_ptr_4bb7(__first, result.__in_),
        __out_: __rewrap_iter_Block_ptr_ptr_1968(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e7f0(
    __first: *const Interval,
    __last: *const Interval,
    __out_first: *mut Interval,
) -> __in_out_result_const_Interval_ptr_Interval_ptr {
    let range = __unwrap_range_34ef(__first, __last);
    let result: __in_out_result_const_Interval_ptr_Interval_ptr = rt::zeroed!(__copy_impl)
        .call_const_Interval_Interval_0(range.first, range.second, __unwrap_iter_Interval_ptr_c99d(__out_first));
    __in_out_result_const_Interval_ptr_Interval_ptr {
        __in_: __rewrap_range_c494(__first, result.__in_),
        __out_: __rewrap_iter_Interval_ptr_6c2e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_db23(
    __first: *const ModuleTypeIndex,
    __last: *const ModuleTypeIndex,
    __out_first: *mut ModuleTypeIndex,
) -> __in_out_result_f29c {
    let range = __unwrap_range_20fd(__first, __last);
    let result: __in_out_result_f29c =
        rt::zeroed!(__copy_impl).call_14cc(range.first, range.second, __unwrap_iter_712e(__out_first));
    __in_out_result_f29c {
        __in_: __rewrap_range_70c5(__first, result.__in_),
        __out_: __rewrap_iter_d376(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_732c(
    __first: *const ValueKind,
    __last: *const ValueKind,
    __out_first: *mut ValueKind,
) -> __in_out_result_899c {
    let range = __unwrap_range_8e37(__first, __last);
    let result: __in_out_result_899c = rt::zeroed!(__copy_impl).call_const_ValueKind_ValueKind_0(
        range.first,
        range.second,
        __unwrap_iter_ValueKind_ptr_28ac(__out_first),
    );
    __in_out_result_899c {
        __in_: __rewrap_range_e128(__first, result.__in_),
        __out_: __rewrap_iter_ValueKind_ptr_1a60(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_516c(
    __first: *const ValueType,
    __last: *const ValueType,
    __out_first: *mut ValueType,
) -> __in_out_result_3610 {
    let range = __unwrap_range_6bf8(__first, __last);
    let result: __in_out_result_3610 = rt::zeroed!(__copy_impl).call_const_ValueType_ValueType_0(
        range.first,
        range.second,
        __unwrap_iter_ValueType_ptr_e31a(__out_first),
    );
    __in_out_result_3610 {
        __in_: __rewrap_range_539b(__first, result.__in_),
        __out_: __rewrap_iter_ValueType_ptr_fa87(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4302(
    __first: *const WasmExport,
    __last: *const WasmExport,
    __out_first: *mut WasmExport,
) -> __in_out_result_09f4 {
    let range = __unwrap_range_db21(__first, __last);
    let result: __in_out_result_09f4 = rt::zeroed!(__copy_impl).call_const_WasmExport_WasmExport_0(
        range.first,
        range.second,
        __unwrap_iter_WasmExport_ptr_a633(__out_first),
    );
    __in_out_result_09f4 {
        __in_: __rewrap_range_9845(__first, result.__in_),
        __out_: __rewrap_iter_WasmExport_ptr_fc23(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7a19(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __out_first: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    let range = __unwrap_range_BasePage_ptr_ptr_b646(__first, __last);
    let result: __in_out_result_BasePage_ptr_ptr_b9d9 = rt::zeroed!(__copy_impl).call_BasePage_ptr_BasePage_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_BasePage_ptr_ptr_bf0f(__out_first),
    );
    __in_out_result_BasePage_ptr_ptr_b9d9 {
        __in_: __rewrap_range_BasePage_ptr_ptr_afb7(__first, result.__in_),
        __out_: __rewrap_iter_BasePage_ptr_ptr_ff60(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5bcb(
    __first: *mut i32,
    __last: *mut i32,
    __out_first: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    let range = __unwrap_range_i32_ptr_i32_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_i32_ptr =
        rt::zeroed!(__copy_impl).call_i32_i32_0(range.first, range.second, __unwrap_iter_i32_ptr_75bc(__out_first));
    __in_out_result_i32_ptr_i32_ptr {
        __in_: __rewrap_range_i32_ptr_i32_ptr_i32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_55db(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
    __out_first: __bit_iterator___bitset_2_128_0,
) -> __in_out_result_2832 {
    let range = __unwrap_range_c03f(__first, __last);
    let result = __copy_impl::call_ee52(range.first, range.second, __unwrap_iter_5a9d(__out_first));
    __in_out_result_2832 {
        __in_: __rewrap_range_e1e0(__first, result.__in_),
        __out_: __rewrap_iter_f80b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_02d8(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __out_first: back_insert_iterator_string,
) -> __in_out_result_f4e4 {
    let range = __unwrap_range_93a3(__first, __last);
    let result: __in_out_result_const_i8_ptr_88eb =
        rt::zeroed!(__copy_impl).call_const_i8_ptr_a69a(range.first, range.second, __unwrap_iter_624e(__out_first));
    __in_out_result_f4e4 {
        __in_: __rewrap_range_41d4(__first, result.__in_),
        __out_: __rewrap_iter_668b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_15f3(
    __first: __wrap_iter_6549,
    __last: __wrap_iter_6549,
    __out_first: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_47f6 {
    let range = __unwrap_range_47ff(__first, __last);
    let result: __in_out_result_d6b9 =
        rt::zeroed!(__copy_impl).call_3f76(range.first, range.second, __unwrap_iter_41dc(__out_first));
    __in_out_result_47f6 {
        __in_: __rewrap_range_cb46(__first, result.__in_),
        __out_: __rewrap_iter_7cb4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_cb14(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __out_first: __wrap_iter_u8_ptr,
) -> __in_out_result_4368 {
    let range = __unwrap_range_98eb(__first, __last);
    let result: __in_out_result_const_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_const_u8_u8_0(range.first, range.second, __unwrap_iter_0d20(__out_first));
    __in_out_result_4368 {
        __in_: __rewrap_range_baaa(__first, result.__in_),
        __out_: __rewrap_iter_4211(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ba3a(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __out_first: *mut u8,
) -> __in_out_result___wrap_iter_const_u8_ptr_u8_ptr {
    let range = __unwrap_range_98eb(__first, __last);
    let result: __in_out_result_const_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_const_u8_u8_0(range.first, range.second, __unwrap_iter_u8_ptr_6b9a(__out_first));
    __in_out_result___wrap_iter_const_u8_ptr_u8_ptr {
        __in_: __rewrap_range_baaa(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b001(
    __first: __wrap_iter_769d,
    __last: __wrap_iter_769d,
    __out_first: *mut DiscriminatedUnion_f0d8,
) -> __in_out_result_4952 {
    let range = __unwrap_range_2e1b(__first, __last);
    let result: __in_out_result_7cd5 =
        rt::zeroed!(__copy_impl).call_2bee(range.first, range.second, __unwrap_iter_c1c3(__out_first));
    __in_out_result_4952 {
        __in_: __rewrap_range_1e65(__first, result.__in_),
        __out_: __rewrap_iter_8baa(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4c8b(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
    __out_first: *mut *mut BasePage,
) -> __in_out_result_a516 {
    let range = __unwrap_range_2d6f(__first, __last);
    let result: __in_out_result_BasePage_ptr_ptr_b9d9 = rt::zeroed!(__copy_impl).call_BasePage_ptr_BasePage_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_BasePage_ptr_ptr_bf0f(__out_first),
    );
    __in_out_result_a516 {
        __in_: __rewrap_range_6419(__first, result.__in_),
        __out_: __rewrap_iter_BasePage_ptr_ptr_ff60(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1080(
    __first: __wrap_iter_545b,
    __last: __wrap_iter_545b,
    __out_first: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_96be {
    let range = __unwrap_range_1276(__first, __last);
    let result: __in_out_result_644b =
        rt::zeroed!(__copy_impl).call_7161(range.first, range.second, __unwrap_iter_d4d9(__out_first));
    __in_out_result_96be {
        __in_: __rewrap_range_c04a(__first, result.__in_),
        __out_: __rewrap_iter_31ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e3f8(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __out_first: __wrap_iter_u8_ptr,
) -> __in_out_result_a6b9 {
    let range = __unwrap_range_e309(__first, __last);
    let result: __in_out_result_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_u8_u8_0(range.first, range.second, __unwrap_iter_0d20(__out_first));
    __in_out_result_a6b9 {
        __in_: __rewrap_range_4553(__first, result.__in_),
        __out_: __rewrap_iter_4211(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4f8c(
    __first: __wrap_iter_u8_ptr,
    __last: __wrap_iter_u8_ptr,
    __out_first: *mut u8,
) -> __in_out_result___wrap_iter_u8_ptr_u8_ptr {
    let range = __unwrap_range_e309(__first, __last);
    let result: __in_out_result_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_u8_u8_0(range.first, range.second, __unwrap_iter_u8_ptr_6b9a(__out_first));
    __in_out_result___wrap_iter_u8_ptr_u8_ptr {
        __in_: __rewrap_range_4553(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6c81(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
    __out_first: back_insert_iterator_vector_MemoryRange,
) -> __in_out_result_84d3 {
    let range = __unwrap_range_db3f(__first, __last);
    let result: __in_out_result_MemoryRange_ptr_b1f4 =
        rt::zeroed!(__copy_impl).call_MemoryRange_ptr_e6ed(range.first, range.second, __unwrap_iter_8ec0(__out_first));
    __in_out_result_84d3 {
        __in_: __rewrap_range_0d4c(__first, result.__in_),
        __out_: __rewrap_iter_0862(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f03f(
    __first: __wrap_iter_AddressRegion_ptr,
    __last: __wrap_iter_AddressRegion_ptr,
    __out_first: *mut AddressRegion,
) -> __in_out_result_4111 {
    let range = __unwrap_range_deaf(__first, __last);
    let result: __in_out_result_0c40 = rt::zeroed!(__copy_impl).call_AddressRegion_AddressRegion_0(
        range.first,
        range.second,
        __unwrap_iter_eeaa(__out_first),
    );
    __in_out_result_4111 {
        __in_: __rewrap_range_c69c(__first, result.__in_),
        __out_: __rewrap_iter_e2ae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_09b3(
    __first: __wrap_iter_Tagged_HeapObject_ptr,
    __last: __wrap_iter_Tagged_HeapObject_ptr,
    __out_first: *mut Tagged_HeapObject,
) -> __in_out_result_9906 {
    let range = __unwrap_range_2da3(__first, __last);
    let result: __in_out_result_1bf5 =
        rt::zeroed!(__copy_impl).call_8308(range.first, range.second, __unwrap_iter_7141(__out_first));
    __in_out_result_9906 {
        __in_: __rewrap_range_39ba(__first, result.__in_),
        __out_: __rewrap_iter_9337(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c07e(
    __first: __wrap_iter_WasmCompilationUnit_ptr,
    __last: __wrap_iter_WasmCompilationUnit_ptr,
    __out_first: *mut WasmCompilationUnit,
) -> __in_out_result_f256 {
    let range = __unwrap_range_cf50(__first, __last);
    let result: __in_out_result_4fb4 =
        rt::zeroed!(__copy_impl).call_fb78(range.first, range.second, __unwrap_iter_8bec(__out_first));
    __in_out_result_f256 {
        __in_: __rewrap_range_eb54(__first, result.__in_),
        __out_: __rewrap_iter_53ee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2162(
    __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __out_first: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d2f4 {
    let range = __unwrap_range_fdb6(__first, __last);
    let result: __in_out_result_d2f4 =
        rt::zeroed!(__copy_impl).call_00b7(range.first, range.second, __unwrap_iter_9796(__out_first));
    __in_out_result_d2f4 {
        __in_: __rewrap_range_32fd(__first, result.__in_),
        __out_: __rewrap_iter_d11b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_89db(
    __first: move_iterator_1808,
    __last: move_iterator_1808,
    __out_first: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_9e08 {
    let range = __unwrap_range_ce35(__first, __last);
    let result: __in_out_result_9e08 =
        rt::zeroed!(__copy_impl).call_ce3b(range.first, range.second, __unwrap_iter_457d(__out_first));
    __in_out_result_9e08 {
        __in_: __rewrap_range_62c1(__first, result.__in_),
        __out_: __rewrap_iter_2632(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2d9d(
    __first: move_iterator___wrap_iter_PooledPage_ptr,
    __last: move_iterator___wrap_iter_PooledPage_ptr,
    __out_first: *mut PooledPage,
) -> __in_out_result_0927 {
    let range = __unwrap_range_7f26(__first, __last);
    let result: __in_out_result_0927 =
        rt::zeroed!(__copy_impl).call_5fa2(range.first, range.second, __unwrap_iter_PooledPage_ptr_956f(__out_first));
    __in_out_result_0927 {
        __in_: __rewrap_range_64f0(__first, result.__in_),
        __out_: __rewrap_iter_PooledPage_ptr_348b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3b9a(
    __first: move_iterator_9eee,
    __last: move_iterator_9eee,
    __out_first: *mut DeserializationUnit,
) -> __in_out_result_4490 {
    let range = __unwrap_range_dd83(__first, __last);
    let result: __in_out_result_4490 =
        rt::zeroed!(__copy_impl).call_ce68(range.first, range.second, __unwrap_iter_385b(__out_first));
    __in_out_result_4490 {
        __in_: __rewrap_range_d16d(__first, result.__in_),
        __out_: __rewrap_iter_31b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_14d5(
    __first: move_iterator_02cd,
    __last: move_iterator_02cd,
    __out_first: *mut UnpublishedWasmCode,
) -> __in_out_result_0aba {
    let range = __unwrap_range_2ae5(__first, __last);
    let result: __in_out_result_0aba =
        rt::zeroed!(__copy_impl).call_6078(range.first, range.second, __unwrap_iter_947a(__out_first));
    __in_out_result_0aba {
        __in_: __rewrap_range_4624(__first, result.__in_),
        __out_: __rewrap_iter_d445(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_309d(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __out_first: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_644b {
    let range = __unwrap_range_2330(__first, __last);
    let result: __in_out_result_644b =
        rt::zeroed!(__copy_impl).call_7161(range.first, range.second, __unwrap_iter_d4d9(__out_first));
    __in_out_result_644b {
        __in_: __rewrap_range_5fd7(__first, result.__in_),
        __out_: __rewrap_iter_31ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a8ac(
    __first: *mut u8,
    __last: *mut u8,
    __out_first: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    let range = __unwrap_range_u8_ptr_u8_ptr(__first, __last);
    let result: __in_out_result_u8_ptr_u8_ptr =
        rt::zeroed!(__copy_impl).call_u8_u8_0(range.first, range.second, __unwrap_iter_u8_ptr_6b9a(__out_first));
    __in_out_result_u8_ptr_u8_ptr {
        __in_: __rewrap_range_u8_ptr_u8_ptr_u8_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_052a(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __out_first: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    let range = __unwrap_range_usize_ptr_ptr_usize_ptr_ptr(__first, __last);
    let result: __in_out_result_usize_ptr_ptr_usize_ptr_ptr = rt::zeroed!(__copy_impl).call_usize_ptr_usize_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_usize_ptr_ptr_112e(__out_first),
    );
    __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
        __in_: __rewrap_range_usize_ptr_ptr_ae78(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_ptr_fdbd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ffcd(
    __first: *mut usize,
    __last: *mut usize,
    __out_first: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    let range = __unwrap_range_usize_ptr_usize_ptr(__first, __last);
    let result: __in_out_result_usize_ptr_usize_ptr = rt::zeroed!(__copy_impl).call_usize_usize_0(
        range.first,
        range.second,
        __unwrap_iter_usize_ptr_4586(__out_first),
    );
    __in_out_result_usize_ptr_usize_ptr {
        __in_: __rewrap_range_usize_ptr_usize_ptr_usize_ptr(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_52c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5a80(
    __first: *mut CpuProfileDeoptFrame,
    __last: *mut CpuProfileDeoptFrame,
    __out_first: *mut CpuProfileDeoptFrame,
) -> __in_out_result_f830 {
    let range = __unwrap_range_e1c0(__first, __last);
    let result: __in_out_result_f830 =
        rt::zeroed!(__copy_impl).call_0bca(range.first, range.second, __unwrap_iter_0376(__out_first));
    __in_out_result_f830 {
        __in_: __rewrap_range_ba87(__first, result.__in_),
        __out_: __rewrap_iter_6f99(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_963a(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __out_first: back_insert_iterator_vector_MemoryRange,
) -> __in_out_result_MemoryRange_ptr_b1f4 {
    let range = __unwrap_range_MemoryRange_ptr_MemoryRange_ptr(__first, __last);
    let result: __in_out_result_MemoryRange_ptr_b1f4 =
        rt::zeroed!(__copy_impl).call_MemoryRange_ptr_e6ed(range.first, range.second, __unwrap_iter_8ec0(__out_first));
    __in_out_result_MemoryRange_ptr_b1f4 {
        __in_: __rewrap_range_MemoryRange_ptr_2e73(__first, result.__in_),
        __out_: __rewrap_iter_0862(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9cc8(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __out_first: *mut AddressRegion,
) -> __in_out_result_0c40 {
    let range = __unwrap_range_707d(__first, __last);
    let result: __in_out_result_0c40 = rt::zeroed!(__copy_impl).call_AddressRegion_AddressRegion_0(
        range.first,
        range.second,
        __unwrap_iter_eeaa(__out_first),
    );
    __in_out_result_0c40 {
        __in_: __rewrap_range_51d9(__first, result.__in_),
        __out_: __rewrap_iter_e2ae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f3d6(
    __first: *mut ContinuationRecord,
    __last: *mut ContinuationRecord,
    __out_first: *mut ContinuationRecord,
) -> __in_out_result_f707 {
    let range = __unwrap_range_2b37(__first, __last);
    let result: __in_out_result_f707 =
        rt::zeroed!(__copy_impl).call_bc0c(range.first, range.second, __unwrap_iter_8229(__out_first));
    __in_out_result_f707 {
        __in_: __rewrap_range_996c(__first, result.__in_),
        __out_: __rewrap_iter_2e39(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_941f(
    __first: *mut Flag,
    __last: *mut Flag,
    __out_first: *mut Flag,
) -> __in_out_result_Flag_ptr_Flag_ptr {
    let range = __unwrap_range_Flag_ptr_Flag_ptr(__first, __last);
    let result: __in_out_result_Flag_ptr_Flag_ptr =
        rt::zeroed!(__copy_impl).call_Flag_Flag_0(range.first, range.second, __unwrap_iter_Flag_ptr_a122(__out_first));
    __in_out_result_Flag_ptr_Flag_ptr {
        __in_: __rewrap_range_Flag_ptr_Flag_ptr_Flag_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Flag_ptr_dea8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_727c(
    __first: *mut MachineRepresentation,
    __last: *mut MachineRepresentation,
    __out_first: *mut MachineRepresentation,
) -> __in_out_result_f99d {
    let range = __unwrap_range_1721(__first, __last);
    let result: __in_out_result_f99d =
        rt::zeroed!(__copy_impl).call_54b3(range.first, range.second, __unwrap_iter_6166(__out_first));
    __in_out_result_f99d {
        __in_: __rewrap_range_f6bf(__first, result.__in_),
        __out_: __rewrap_iter_5a8f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_69c6(
    __first: *const *mut MutablePage,
    __last: *const *mut MutablePage,
    __out_first: *mut *mut MutablePage,
) -> __in_out_result_dcc9 {
    let range = __unwrap_range_4241(__first, __last);
    let result: __in_out_result_dcc9 =
        rt::zeroed!(__copy_impl).call_4686(range.first, range.second, __unwrap_iter_39e3(__out_first));
    __in_out_result_dcc9 {
        __in_: __rewrap_range_9dd6(__first, result.__in_),
        __out_: __rewrap_iter_3e35(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4934(
    __first: *const *mut ReadOnlyPage,
    __last: *const *mut ReadOnlyPage,
    __out_first: *mut *mut ReadOnlyPage,
) -> __in_out_result_1e5b {
    let range = __unwrap_range_21a8(__first, __last);
    let result: __in_out_result_1e5b =
        rt::zeroed!(__copy_impl).call_0881(range.first, range.second, __unwrap_iter_d5ab(__out_first));
    __in_out_result_1e5b {
        __in_: __rewrap_range_a144(__first, result.__in_),
        __out_: __rewrap_iter_2ce4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f57a(
    __first: *mut Tagged_Context,
    __last: *mut Tagged_Context,
    __out_first: *mut Tagged_Context,
) -> __in_out_result_e258 {
    let range = __unwrap_range_4d6c(__first, __last);
    let result: __in_out_result_e258 = rt::zeroed!(__copy_impl).call_Tagged_Context_Tagged_Context_0(
        range.first,
        range.second,
        __unwrap_iter_b65f(__out_first),
    );
    __in_out_result_e258 {
        __in_: __rewrap_range_f6cc(__first, result.__in_),
        __out_: __rewrap_iter_bd01(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_53d1(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __out_first: *mut Tagged_HeapObject,
) -> __in_out_result_1bf5 {
    let range = __unwrap_range_8c00(__first, __last);
    let result: __in_out_result_1bf5 =
        rt::zeroed!(__copy_impl).call_8308(range.first, range.second, __unwrap_iter_7141(__out_first));
    __in_out_result_1bf5 {
        __in_: __rewrap_range_6799(__first, result.__in_),
        __out_: __rewrap_iter_9337(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bc1c(
    __first: *mut Tagged_NativeContext,
    __last: *mut Tagged_NativeContext,
    __out_first: *mut Tagged_NativeContext,
) -> __in_out_result_c403 {
    let range = __unwrap_range_2530(__first, __last);
    let result: __in_out_result_c403 =
        rt::zeroed!(__copy_impl).call_d42c(range.first, range.second, __unwrap_iter_8306(__out_first));
    __in_out_result_c403 {
        __in_: __rewrap_range_e5c1(__first, result.__in_),
        __out_: __rewrap_iter_bf80(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d13b(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __out_first: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    let range = __unwrap_range_d65d(__first, __last);
    let result: __in_out_result_6091 =
        rt::zeroed!(__copy_impl).call_b7b6(range.first, range.second, __unwrap_iter_a005(__out_first));
    __in_out_result_6091 {
        __in_: __rewrap_range_87ea(__first, result.__in_),
        __out_: __rewrap_iter_c90d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7c24(
    __first: *mut *mut MoveOperands,
    __last: *mut *mut MoveOperands,
    __out_first: *mut *mut MoveOperands,
) -> __in_out_result_542a {
    let range = __unwrap_range_1e31(__first, __last);
    let result: __in_out_result_542a =
        rt::zeroed!(__copy_impl).call_MoveOperands_ptr_5f0d(range.first, range.second, __unwrap_iter_bfab(__out_first));
    __in_out_result_542a {
        __in_: __rewrap_range_ffbd(__first, result.__in_),
        __out_: __rewrap_iter_e81c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8926(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __out_first: *mut *mut Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
    let range = __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_d58ed(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 = rt::zeroed!(__copy_impl)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_85f1d(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_d11b(__out_first),
        );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_50646 {
        __in_: __rewrap_range_Node_ptr_ptr_0b32(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_c16f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4421(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __out_first: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_9129(__first, __last);
    let result: __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_4eb9f(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_d11b(__out_first),
        );
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_d436(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_c16f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9e3e(
    __first: *mut *mut ObjectData,
    __last: *mut *mut ObjectData,
    __out_first: *mut *mut ObjectData,
) -> __in_out_result_e3ab {
    let range = __unwrap_range_da21(__first, __last);
    let result: __in_out_result_e3ab = rt::zeroed!(__copy_impl).call_ObjectData_ptr_ObjectData_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_efe4(__out_first),
    );
    __in_out_result_e3ab {
        __in_: __rewrap_range_3455(__first, result.__in_),
        __out_: __rewrap_iter_3eed(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fe77(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
    __out_first: *mut UseInterval,
) -> __in_out_result_UseInterval_ptr_UseInterval_ptr {
    let range = __unwrap_range_UseInterval_ptr_UseInterval_ptr(__first, __last);
    let result: __in_out_result_UseInterval_ptr_UseInterval_ptr = rt::zeroed!(__copy_impl)
        .call_UseInterval_UseInterval_0(range.first, range.second, __unwrap_iter_UseInterval_ptr_d58f(__out_first));
    __in_out_result_UseInterval_ptr_UseInterval_ptr {
        __in_: __rewrap_range_UseInterval_ptr_0ce4(__first, result.__in_),
        __out_: __rewrap_iter_UseInterval_ptr_a10d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7cf1(
    __first: *mut *mut UsePosition,
    __last: *mut *mut UsePosition,
    __out_first: *mut *mut UsePosition,
) -> __in_out_result_d0de {
    let range = __unwrap_range_e9bc(__first, __last);
    let result: __in_out_result_d0de =
        rt::zeroed!(__copy_impl).call_UsePosition_ptr_1ed8(range.first, range.second, __unwrap_iter_aae9(__out_first));
    __in_out_result_d0de {
        __in_: __rewrap_range_b69d(__first, result.__in_),
        __out_: __rewrap_iter_3bf9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_181e(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __out_first: *mut *mut Block,
) -> __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
    let range = __Cr___unwrap_range_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_35_a8469(__first, __last);
    let result: __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 = rt::zeroed!(__copy_impl)
        .call_Block_ptr_Block_ptr_0(range.first, range.second, __unwrap_iter_Block_ptr_ptr_dfdc(__out_first));
    __Cr___in_out_result_Block_ptr_ptr_Block_ptr_ptr_41114 {
        __in_: __rewrap_range_Block_ptr_ptr_395e(__first, result.__in_),
        __out_: __rewrap_iter_Block_ptr_ptr_28c8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fbbf(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __out_first: *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    let range = __unwrap_range_OpIndex_ptr_OpIndex_ptr(__first, __last);
    let result: __in_out_result_OpIndex_ptr_OpIndex_ptr = rt::zeroed!(__copy_impl).call_OpIndex_OpIndex_0(
        range.first,
        range.second,
        __unwrap_iter_OpIndex_ptr_1faf(__out_first),
    );
    __in_out_result_OpIndex_ptr_OpIndex_ptr {
        __in_: __rewrap_range_OpIndex_ptr_156b(__first, result.__in_),
        __out_: __rewrap_iter_OpIndex_ptr_e674(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bd15(
    __first: *mut V_Object,
    __last: *mut V_Object,
    __out_first: *mut OpIndex,
) -> __in_out_result_V_Object_ptr_OpIndex_ptr {
    let range = __unwrap_range_V_Object_ptr_V_Object_ptr(__first, __last);
    let result: __in_out_result_V_Object_ptr_OpIndex_ptr = rt::zeroed!(__copy_impl).call_V_Object_ptr_5687(
        range.first,
        range.second,
        __unwrap_iter_OpIndex_ptr_1faf(__out_first),
    );
    __in_out_result_V_Object_ptr_OpIndex_ptr {
        __in_: __rewrap_range_V_Object_ptr_05f9(__first, result.__in_),
        __out_: __rewrap_iter_OpIndex_ptr_e674(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f9a9(
    __first: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __last: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __out_first: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> __in_out_result_62d3 {
    let range = __unwrap_range_c8d0(__first, __last);
    let result: __in_out_result_62d3 = rt::zeroed!(__copy_impl).call_ShuffleWindow_ShuffleWindow_0(
        range.first,
        range.second,
        __unwrap_iter_1bc1(__out_first),
    );
    __in_out_result_62d3 {
        __in_: __rewrap_range_b463(__first, result.__in_),
        __out_: __rewrap_iter_94c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9890(
    __first: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __last: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __out_first: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> __in_out_result_bbb5 {
    let range = __unwrap_range_65f5(__first, __last);
    let result: __in_out_result_bbb5 = rt::zeroed!(__copy_impl).call_BasicBlock_ptr_BasicBlock_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_4acb(__out_first),
    );
    __in_out_result_bbb5 {
        __in_: __rewrap_range_a21d(__first, result.__in_),
        __out_: __rewrap_iter_db7b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b18f(
    __first: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __last: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __out_first: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> __in_out_result_0651 {
    let range = __unwrap_range_cd51(__first, __last);
    let result: __in_out_result_0651 =
        rt::zeroed!(__copy_impl).call_4cbe(range.first, range.second, __unwrap_iter_4acb(__out_first));
    __in_out_result_0651 {
        __in_: __rewrap_range_1908(__first, result.__in_),
        __out_: __rewrap_iter_db7b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_b322(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
    __out_first: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
    let range = __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_0c89b(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 = rt::zeroed!(__copy_impl)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_9cd93(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_785f(__out_first),
        );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_49485 {
        __in_: __rewrap_range_Node_ptr_ptr_1181(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_8471(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e5d0(
    __first: *const *mut SubgraphBase_3fd1_Variable,
    __last: *const *mut SubgraphBase_3fd1_Variable,
    __out_first: *mut *mut SubgraphBase_3fd1_Variable,
) -> __in_out_result_8d39 {
    let range = __unwrap_range_99de(__first, __last);
    let result: __in_out_result_8d39 =
        rt::zeroed!(__copy_impl).call_9e2a(range.first, range.second, __unwrap_iter_Variable_ptr_ptr_10aa(__out_first));
    __in_out_result_8d39 {
        __in_: __rewrap_range_0743(__first, result.__in_),
        __out_: __rewrap_iter_Variable_ptr_ptr_8bc4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7483(
    __first: *mut CallTarget,
    __last: *mut CallTarget,
    __out_first: *mut CallTarget,
) -> __in_out_result_CallTarget_ptr_CallTarget_ptr {
    let range = __unwrap_range_CallTarget_ptr_CallTarget_ptr(__first, __last);
    let result: __in_out_result_CallTarget_ptr_CallTarget_ptr = rt::zeroed!(__copy_impl).call_CallTarget_CallTarget_0(
        range.first,
        range.second,
        __unwrap_iter_CallTarget_ptr_911a(__out_first),
    );
    __in_out_result_CallTarget_ptr_CallTarget_ptr {
        __in_: __rewrap_range_CallTarget_ptr_2780(__first, result.__in_),
        __out_: __rewrap_iter_CallTarget_ptr_ea7b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_74af(
    __first: *mut LiftoffVarState,
    __last: *mut LiftoffVarState,
    __out_first: *mut LiftoffVarState,
) -> __in_out_result_654a {
    let range = __unwrap_range_6f35(__first, __last);
    let result: __in_out_result_654a =
        rt::zeroed!(__copy_impl).call_LiftoffVarState_a640(range.first, range.second, __unwrap_iter_0fde(__out_first));
    __in_out_result_654a {
        __in_: __rewrap_range_0b26(__first, result.__in_),
        __out_: __rewrap_iter_3a27(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fcbd(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __out_first: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    let range = __unwrap_range_WasmCode_ptr_ptr_11f0(__first, __last);
    let result: __in_out_result_WasmCode_ptr_ptr_36d3 = rt::zeroed!(__copy_impl).call_WasmCode_ptr_WasmCode_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_WasmCode_ptr_ptr_5870(__out_first),
    );
    __in_out_result_WasmCode_ptr_ptr_36d3 {
        __in_: __rewrap_range_WasmCode_ptr_ptr_4b25(__first, result.__in_),
        __out_: __rewrap_iter_WasmCode_ptr_ptr_4c24(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_855b(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __out_first: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    let range = __unwrap_range_89bd(__first, __last);
    let result: __in_out_result_4fb4 =
        rt::zeroed!(__copy_impl).call_fb78(range.first, range.second, __unwrap_iter_8bec(__out_first));
    __in_out_result_4fb4 {
        __in_: __rewrap_range_5fee(__first, result.__in_),
        __out_: __rewrap_iter_53ee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4964(
    __first: *const Option<unsafe fn(*mut Isolate)>,
    __last: *const Option<unsafe fn(*mut Isolate)>,
    __out_first: *mut Option<unsafe fn(*mut Isolate)>,
) -> __in_out_result_const_fn_ptr_fn_ptr {
    let range = __unwrap_range_const_fn_ptr_const_fn_ptr(__first, __last);
    let result: __in_out_result_const_fn_ptr_fn_ptr =
        rt::zeroed!(__copy_impl).call_const_fn_fn_0(range.first, range.second, __unwrap_iter_fn_ptr_7af0(__out_first));
    __in_out_result_const_fn_ptr_fn_ptr {
        __in_: __rewrap_range_const_fn_ptr_99b9(__first, result.__in_),
        __out_: __rewrap_iter_fn_ptr_fn_ptr_252e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3f51(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __out_first: *mut *mut Formatter_State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    let range = __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_e98be(__first, __last);
    let result: __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
            .__Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_4c0c4(
                range.first,
                range.second,
                __unwrap_iter_State_ptr_ptr_2f75(__out_first),
            );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
        __in_: __rewrap_range_State_ptr_ptr_f999(__first, result.__in_),
        __out_: __rewrap_iter_State_ptr_ptr_9c8e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_15f1(
    __first: *mut u16,
    __last: *mut u16,
    __out_first: *mut u16,
) -> __in_out_result_u16_ptr_u16_ptr {
    let range = __unwrap_range_u16_ptr_u16_ptr(__first, __last);
    let result: __in_out_result_u16_ptr_u16_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_u16_u16_0_u16_ptr_u16_ptr_u16_ptr_const_110_78222(
            range.first,
            range.second,
            __unwrap_iter_u16_ptr_cd74(__out_first),
        );
    __in_out_result_u16_ptr_u16_ptr {
        __in_: __rewrap_range_u16_ptr_u16_ptr_u16_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u16_ptr_u16_ptr_6fdb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4249(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __out_first: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    let range = __unwrap_range_BasePage_ptr_ptr_b646(__first, __last);
    let result: __in_out_result_BasePage_ptr_ptr_b9d9 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_BasePage_ptr_BasePage_ptr_0(range.first, range.second, __unwrap_iter_BasePage_ptr_ptr_bf0f(__out_first));
    __in_out_result_BasePage_ptr_ptr_b9d9 {
        __in_: __rewrap_range_BasePage_ptr_ptr_afb7(__first, result.__in_),
        __out_: __rewrap_iter_BasePage_ptr_ptr_ff60(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_56fb(
    __first: *mut f64,
    __last: *mut f64,
    __out_first: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    let range = __unwrap_range_f64_ptr_f64_ptr(__first, __last);
    let result: __in_out_result_f64_ptr_f64_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f64_f64_0(
        range.first,
        range.second,
        __unwrap_iter_f64_ptr_78d3(__out_first),
    );
    __in_out_result_f64_ptr_f64_ptr {
        __in_: __rewrap_range_f64_ptr_f64_ptr_f64_ptr(__first, result.__in_),
        __out_: __rewrap_iter_f64_ptr_f64_ptr_3aa2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_49d5(
    __first: *mut f32,
    __last: *mut f32,
    __out_first: *mut f32,
) -> __in_out_result_f32_ptr_f32_ptr {
    let range = __unwrap_range_f32_ptr_f32_ptr(__first, __last);
    let result: __in_out_result_f32_ptr_f32_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f32_f32_0(
        range.first,
        range.second,
        __unwrap_iter_f32_ptr_c86e(__out_first),
    );
    __in_out_result_f32_ptr_f32_ptr {
        __in_: __rewrap_range_f32_ptr_f32_ptr_f32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_f32_ptr_f32_ptr_a995(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0fa3(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __out_first: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    let range = __unwrap_range_i32_ptr_ptr_i32_ptr_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_ptr_i32_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_i32_ptr_i32_ptr_0(range.first, range.second, __unwrap_iter_i32_ptr_ptr_7e1d(__out_first));
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
        __in_: __rewrap_range_i32_ptr_ptr_6a77(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_ptr_27c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6af2(
    __first: *mut i32,
    __last: *mut i32,
    __out_first: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    let range = __unwrap_range_i32_ptr_i32_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_i32_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_i32_i32_0(
        range.first,
        range.second,
        __unwrap_iter_i32_ptr_75bc(__out_first),
    );
    __in_out_result_i32_ptr_i32_ptr {
        __in_: __rewrap_range_i32_ptr_i32_ptr_i32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0fe4(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result_cb83 {
    let range = __unwrap_range_82d1(__first, __last);
    let result: __in_out_result_cb83 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_0616(
        range.first,
        range.second,
        __unwrap_iter_366b(__out_first),
    );
    __in_out_result_cb83 {
        __in_: __rewrap_range_d445(__first, result.__in_),
        __out_: __rewrap_iter_24f8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_69a7(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result_7f9c {
    let range = __unwrap_range_e995(__first, __last);
    let result: __in_out_result_7f9c = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_680b(
        range.first,
        range.second,
        __unwrap_iter_147e(__out_first),
    );
    __in_out_result_7f9c {
        __in_: __rewrap_range_a805(__first, result.__in_),
        __out_: __rewrap_iter_f603(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_19e9(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __out_first: *mut *mut __state_i8,
) -> __in_out_result_c4be {
    let range = __unwrap_range_47f5(__first, __last);
    let result: __in_out_result_c4be = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call___state_i8_ptr___state_i8_ptr_0(range.first, range.second, __unwrap_iter_8e94(__out_first));
    __in_out_result_c4be {
        __in_: __rewrap_range_5c23(__first, result.__in_),
        __out_: __rewrap_iter_99dd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e9b3(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __out_first: __wrap_iter_CaseInfo_ptr,
) -> __in_out_result_c35e {
    let range = __unwrap_range_d308(__first, __last);
    let result: __in_out_result_CaseInfo_ptr_CaseInfo_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_CaseInfo_CaseInfo_0(range.first, range.second, __unwrap_iter_800a(__out_first));
    __in_out_result_c35e {
        __in_: __rewrap_range_2e13(__first, result.__in_),
        __out_: __rewrap_iter_909e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_70ab(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __out_first: __wrap_iter_WasmExport_ptr,
) -> __in_out_result_5596 {
    let range = __unwrap_range_4be7(__first, __last);
    let result: __in_out_result_WasmExport_ptr_WasmExport_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_WasmExport_WasmExport_0(range.first, range.second, __unwrap_iter_739e(__out_first));
    __in_out_result_5596 {
        __in_: __rewrap_range_166e(__first, result.__in_),
        __out_: __rewrap_iter_efb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_35d1(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __out_first: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> __in_out_result_16f0 {
    let range = __unwrap_range_f98a(__first, __last);
    let result: __in_out_result_16f0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_e3f7(
        range.first,
        range.second,
        __unwrap_iter_6075(__out_first),
    );
    __in_out_result_16f0 {
        __in_: __rewrap_range_4261(__first, result.__in_),
        __out_: __rewrap_iter_b0f7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_15e7(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __out_first: *mut *mut pair_i32_V8StackTraceId,
) -> __in_out_result_d8d4 {
    let range = __unwrap_range_f2b3(__first, __last);
    let result: __in_out_result_d8d4 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_9d5a(
        range.first,
        range.second,
        __unwrap_iter_32b2(__out_first),
    );
    __in_out_result_d8d4 {
        __in_: __rewrap_range_4080(__first, result.__in_),
        __out_: __rewrap_iter_6c09(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_04be(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __out_first: *mut pair_span_const_u8_span_const_u8,
) -> __in_out_result_87c7 {
    let range = __unwrap_range_c895(__first, __last);
    let result: __in_out_result_87c7 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_d43f(
        range.first,
        range.second,
        __unwrap_iter_41dc(__out_first),
    );
    __in_out_result_87c7 {
        __in_: __rewrap_range_a6e0(__first, result.__in_),
        __out_: __rewrap_iter_7cb4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_788c(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __out_first: *mut pair_span_const_u8_f2cd,
) -> __in_out_result_0387 {
    let range = __unwrap_range_097d(__first, __last);
    let result: __in_out_result_0387 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_48ba(
        range.first,
        range.second,
        __unwrap_iter_05b5(__out_first),
    );
    __in_out_result_0387 {
        __in_: __rewrap_range_4014(__first, result.__in_),
        __out_: __rewrap_iter_db20(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f444(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __out_first: *mut *mut pair_usize_usize,
) -> __in_out_result_947e {
    let range = __unwrap_range_bdf1(__first, __last);
    let result: __in_out_result_947e = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_31f5(
        range.first,
        range.second,
        __unwrap_iter_eec3(__out_first),
    );
    __in_out_result_947e {
        __in_: __rewrap_range_b8a2(__first, result.__in_),
        __out_: __rewrap_iter_725c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_742c(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __out_first: *mut *mut pair_Tagged_String__i32,
) -> __in_out_result_e60d {
    let range = __unwrap_range_485c(__first, __last);
    let result: __in_out_result_e60d = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_459f(
        range.first,
        range.second,
        __unwrap_iter_5132(__out_first),
    );
    __in_out_result_e60d {
        __in_: __rewrap_range_819b(__first, result.__in_),
        __out_: __rewrap_iter_7828(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9e29(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __out_first: *mut *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_80c2 {
    let range = __unwrap_range_f881(__first, __last);
    let result: __in_out_result_80c2 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_2717(
        range.first,
        range.second,
        __unwrap_iter_f9cb(__out_first),
    );
    __in_out_result_80c2 {
        __in_: __rewrap_range_bcda(__first, result.__in_),
        __out_: __rewrap_iter_9f54(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2766(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    let range = __unwrap_range_2207(__first, __last);
    let result: __in_out_result_8d70 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_93d6(
        range.first,
        range.second,
        __unwrap_iter_366b(__out_first),
    );
    __in_out_result_8d70 {
        __in_: __rewrap_range_8d36(__first, result.__in_),
        __out_: __rewrap_iter_24f8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ec99(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __out_first: *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_6aa4 {
    let range = __unwrap_range_2207(__first, __last);
    let result: __in_out_result_6aa4 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_8660(
        range.first,
        range.second,
        __unwrap_iter_8303(__out_first),
    );
    __in_out_result_6aa4 {
        __in_: __rewrap_range_8d36(__first, result.__in_),
        __out_: __rewrap_iter_659f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d9cf(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __out_first: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_82af {
    let range = __unwrap_range_6988(__first, __last);
    let result: __in_out_result_82af = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ea3d(
        range.first,
        range.second,
        __unwrap_iter_ac75(__out_first),
    );
    __in_out_result_82af {
        __in_: __rewrap_range_a813(__first, result.__in_),
        __out_: __rewrap_iter_2481(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3969(
    __first: *mut string,
    __last: *mut string,
    __out_first: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    let range = __unwrap_range_string_ptr_string_ptr(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_e8550(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_a0a5(__out_first),
        );
    __in_out_result_string_ptr_string_ptr {
        __in_: __rewrap_range_string_ptr_string_ptr_string_ptr(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_6f15(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_430e(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __out_first: *mut *mut unique_ptr_IdleTask,
) -> __in_out_result_99ce {
    let range = __unwrap_range_c789(__first, __last);
    let result: __in_out_result_99ce = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_df4d(
        range.first,
        range.second,
        __unwrap_iter_6a0c(__out_first),
    );
    __in_out_result_99ce {
        __in_: __rewrap_range_bf23_unique_ptr_IdleTask_ptr_ptr(__first, result.__in_),
        __out_: __rewrap_iter_3bee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2ef0(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __out_first: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_001b {
    let range = __unwrap_range_2210(__first, __last);
    let result: __in_out_result_001b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_353d(
        range.first,
        range.second,
        __unwrap_iter_d1f3(__out_first),
    );
    __in_out_result_001b {
        __in_: __rewrap_range_de0f(__first, result.__in_),
        __out_: __rewrap_iter_49b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d85e(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
    __out_first: *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_d72d {
    let range = __unwrap_range_c433(__first, __last);
    let result: __in_out_result_d72d = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1e63(
        range.first,
        range.second,
        __unwrap_iter_9796(__out_first),
    );
    __in_out_result_d72d {
        __in_: __rewrap_range_3b39(__first, result.__in_),
        __out_: __rewrap_iter_d11b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c7c4(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __out_first: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> __in_out_result_67e9 {
    let range = __unwrap_range_0bec(__first, __last);
    let result: __in_out_result_67e9 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f8dd(
        range.first,
        range.second,
        __unwrap_iter_f2b9(__out_first),
    );
    __in_out_result_67e9 {
        __in_: __rewrap_range_1c2f(__first, result.__in_),
        __out_: __rewrap_iter_0f82(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_13ef(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __out_first: *mut *mut unique_ptr_DelayedEventBase,
) -> __in_out_result_ef91 {
    let range = __unwrap_range_ebe8(__first, __last);
    let result: __in_out_result_ef91 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f080(
        range.first,
        range.second,
        __unwrap_iter_d0e3(__out_first),
    );
    __in_out_result_ef91 {
        __in_: __rewrap_range_3687(__first, result.__in_),
        __out_: __rewrap_iter_2b69(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_997f(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __out_first: *mut *mut unique_ptr_V8ConsoleMessage,
) -> __in_out_result_06da {
    let range = __unwrap_range_afe4(__first, __last);
    let result: __in_out_result_06da = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_e256(
        range.first,
        range.second,
        __unwrap_iter_b8ed(__out_first),
    );
    __in_out_result_06da {
        __in_: __rewrap_range_a4ca(__first, result.__in_),
        __out_: __rewrap_iter_e5bd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7c22(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __out_first: *mut unique_ptr_Inspectable,
) -> __in_out_result_25de {
    let range = __unwrap_range_c5c8(__first, __last);
    let result: __in_out_result_25de = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_219b(
        range.first,
        range.second,
        __unwrap_iter_4c14(__out_first),
    );
    __in_out_result_25de {
        __in_: __rewrap_range_2d38(__first, result.__in_),
        __out_: __rewrap_iter_bc31(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8d50(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
    __out_first: *mut variant_HistogramUpdate_4b84,
) -> __in_out_result_644b {
    let range = __unwrap_range_2330(__first, __last);
    let result: __in_out_result_644b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_72bd(
        range.first,
        range.second,
        __unwrap_iter_d4d9(__out_first),
    );
    __in_out_result_644b {
        __in_: __rewrap_range_5fd7(__first, result.__in_),
        __out_: __rewrap_iter_31ce(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_86fc(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __out_first: *mut *mut vector_DeserializationUnit,
) -> __in_out_result_f9b0 {
    let range = __unwrap_range_a584(__first, __last);
    let result: __in_out_result_f9b0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_c7b5(
        range.first,
        range.second,
        __unwrap_iter_7ba2(__out_first),
    );
    __in_out_result_f9b0 {
        __in_: __rewrap_range_3aa7(__first, result.__in_),
        __out_: __rewrap_iter_524d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8cab(
    __first: *mut u8,
    __last: *mut u8,
    __out_first: *mut u8,
) -> __in_out_result_u8_ptr_u8_ptr {
    let range = __unwrap_range_u8_ptr_u8_ptr(__first, __last);
    let result: __in_out_result_u8_ptr_u8_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_u8_u8_0(
        range.first,
        range.second,
        __unwrap_iter_u8_ptr_6b9a(__out_first),
    );
    __in_out_result_u8_ptr_u8_ptr {
        __in_: __rewrap_range_u8_ptr_u8_ptr_u8_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u8_ptr_u8_ptr_62e3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e576(
    __first: *mut u32,
    __last: *mut u32,
    __out_first: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    let range = __unwrap_range_u32_ptr_u32_ptr(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_u32_u32_0(
        range.first,
        range.second,
        __unwrap_iter_u32_ptr_9efb(__out_first),
    );
    __in_out_result_u32_ptr_u32_ptr {
        __in_: __rewrap_range_u32_ptr_u32_ptr_u32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u32_ptr_u32_ptr_7e41(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4dd8(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __out_first: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    let range = __unwrap_range_usize_ptr_ptr_usize_ptr_ptr(__first, __last);
    let result: __in_out_result_usize_ptr_ptr_usize_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_usize_ptr_usize_ptr_0(range.first, range.second, __unwrap_iter_usize_ptr_ptr_112e(__out_first));
    __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
        __in_: __rewrap_range_usize_ptr_ptr_ae78(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_ptr_fdbd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_091e(
    __first: *mut usize,
    __last: *mut usize,
    __out_first: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    let range = __unwrap_range_usize_ptr_usize_ptr(__first, __last);
    let result: __in_out_result_usize_ptr_usize_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_usize_usize_0(range.first, range.second, __unwrap_iter_usize_ptr_4586(__out_first));
    __in_out_result_usize_ptr_usize_ptr {
        __in_: __rewrap_range_usize_ptr_usize_ptr_usize_ptr(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_52c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_75dd(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __out_first: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    let range = __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_f84f6(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
            .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_7124d(
                range.first,
                range.second,
                __unwrap_iter_Node_ptr_ptr_eb0f(__out_first),
            );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
        __in_: __rewrap_range_Node_ptr_ptr_2a82(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_d37e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_dde2(
    __first: *mut Isolate_UseCounterFeature,
    __last: *mut Isolate_UseCounterFeature,
    __out_first: *mut Isolate_UseCounterFeature,
) -> __in_out_result_0344 {
    let range = __unwrap_range_f725(__first, __last);
    let result: __in_out_result_0344 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_4789(
        range.first,
        range.second,
        __unwrap_iter_86de(__out_first),
    );
    __in_out_result_0344 {
        __in_: __rewrap_range_eb8b(__first, result.__in_),
        __out_: __rewrap_iter_d1c4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d0f2(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __out_first: *mut AddressRegion,
) -> __in_out_result_0c40 {
    let range = __unwrap_range_707d(__first, __last);
    let result: __in_out_result_0c40 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_AddressRegion_AddressRegion_0(range.first, range.second, __unwrap_iter_eeaa(__out_first));
    __in_out_result_0c40 {
        __in_: __rewrap_range_51d9(__first, result.__in_),
        __out_: __rewrap_iter_e2ae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8757(
    __first: *mut Vector_const_u8,
    __last: *mut Vector_const_u8,
    __out_first: *mut Vector_const_u8,
) -> __in_out_result_2e7b {
    let range = __unwrap_range_6250(__first, __last);
    let result: __in_out_result_2e7b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Vector_const_u8_b53c(
        range.first,
        range.second,
        __unwrap_iter_b3ed(__out_first),
    );
    __in_out_result_2e7b {
        __in_: __rewrap_range_61fe(__first, result.__in_),
        __out_: __rewrap_iter_8c05(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6131(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __out_first: *mut *mut CpuProfile_SampleInfo,
) -> __in_out_result_d0bc {
    let range = __unwrap_range_f15b(__first, __last);
    let result: __in_out_result_d0bc = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_SampleInfo_ptr_SampleInfo_ptr_0(range.first, range.second, __unwrap_iter_c79b(__out_first));
    __in_out_result_d0bc {
        __in_: __rewrap_range_9e3a(__first, result.__in_),
        __out_: __rewrap_iter_a303(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bd26(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __out_first: *mut *mut DeoptimizationLiteral,
) -> __in_out_result_40ad {
    let range = __unwrap_range_b1e5(__first, __last);
    let result: __in_out_result_40ad = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f34f(
        range.first,
        range.second,
        __unwrap_iter_f3ea(__out_first),
    );
    __in_out_result_40ad {
        __in_: __rewrap_range_cf37(__first, result.__in_),
        __out_: __rewrap_iter_fa5d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cde4(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __out_first: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> __in_out_result_fc06 {
    let range = __unwrap_range_a6a1(__first, __last);
    let result: __in_out_result_fc06 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_63ce(
        range.first,
        range.second,
        __unwrap_iter_4fe8(__out_first),
    );
    __in_out_result_fc06 {
        __in_: __rewrap_range_ea88(__first, result.__in_),
        __out_: __rewrap_iter_b6fe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_85ae(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __out_first: *mut *mut Handle_TrustedObject,
) -> __in_out_result_b88b {
    let range = __unwrap_range_f340(__first, __last);
    let result: __in_out_result_b88b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_acfa(
        range.first,
        range.second,
        __unwrap_iter_843f(__out_first),
    );
    __in_out_result_b88b {
        __in_: __rewrap_range_fbcb(__first, result.__in_),
        __out_: __rewrap_iter_a43f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fdc9(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __out_first: *mut *mut HeapEntry,
) -> __in_out_result_9b12 {
    let range = __unwrap_range_489f(__first, __last);
    let result: __in_out_result_9b12 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_HeapEntry_ptr_HeapEntry_ptr_0(range.first, range.second, __unwrap_iter_4575(__out_first));
    __in_out_result_9b12 {
        __in_: __rewrap_range_f2e6(__first, result.__in_),
        __out_: __rewrap_iter_f94b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4c68(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __out_first: *mut *mut HeapGraphEdge,
) -> __in_out_result_e4d9 {
    let range = __unwrap_range_b8d0(__first, __last);
    let result: __in_out_result_e4d9 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_62fd(
        range.first,
        range.second,
        __unwrap_iter_b1ca(__out_first),
    );
    __in_out_result_e4d9 {
        __in_: __rewrap_range_0d6d(__first, result.__in_),
        __out_: __rewrap_iter_4443(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6ce6(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __out_first: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_7040 {
    let range = __unwrap_range_7324(__first, __last);
    let result: __in_out_result_7040 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1e8f(
        range.first,
        range.second,
        __unwrap_iter_457d(__out_first),
    );
    __in_out_result_7040 {
        __in_: __rewrap_range_fa79(__first, result.__in_),
        __out_: __rewrap_iter_2632(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_016e(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __out_first: *mut PooledPage,
) -> __in_out_result_PooledPage_ptr_PooledPage_ptr {
    let range = __unwrap_range_PooledPage_ptr_PooledPage_ptr(__first, __last);
    let result: __in_out_result_PooledPage_ptr_PooledPage_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_PooledPage_ptr_e9cf(range.first, range.second, __unwrap_iter_PooledPage_ptr_956f(__out_first));
    __in_out_result_PooledPage_ptr_PooledPage_ptr {
        __in_: __rewrap_range_PooledPage_ptr_8975(__first, result.__in_),
        __out_: __rewrap_iter_PooledPage_ptr_348b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_eca1(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __out_first: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> __in_out_result_3a21 {
    let range = __unwrap_range_b166(__first, __last);
    let result: __in_out_result_3a21 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_4716(
        range.first,
        range.second,
        __unwrap_iter_0234(__out_first),
    );
    __in_out_result_3a21 {
        __in_: __rewrap_range_6e35(__first, result.__in_),
        __out_: __rewrap_iter_7c9c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a62a(
    __first: *mut Tagged_HeapObject,
    __last: *mut Tagged_HeapObject,
    __out_first: *mut Tagged_HeapObject,
) -> __in_out_result_1bf5 {
    let range = __unwrap_range_8c00(__first, __last);
    let result: __in_out_result_1bf5 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1e40(
        range.first,
        range.second,
        __unwrap_iter_7141(__out_first),
    );
    __in_out_result_1bf5 {
        __in_: __rewrap_range_6799(__first, result.__in_),
        __out_: __rewrap_iter_9337(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d34a(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __out_first: *mut *mut *mut TurbofanCompilationJob,
) -> __in_out_result_982e {
    let range = __unwrap_range_127b(__first, __last);
    let result: __in_out_result_982e = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_dfde(
        range.first,
        range.second,
        __unwrap_iter_f2e4(__out_first),
    );
    __in_out_result_982e {
        __in_: __rewrap_range_22f3(__first, result.__in_),
        __out_: __rewrap_iter_41a9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a0fc(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result_8c2d {
    let range = __unwrap_range_7494(__first, __last);
    let result: __in_out_result_8c2d = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_4107(
        range.first,
        range.second,
        __unwrap_iter_147e(__out_first),
    );
    __in_out_result_8c2d {
        __in_: __rewrap_range_ee5f(__first, result.__in_),
        __out_: __rewrap_iter_f603(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_65f7(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __out_first: *mut *mut TurbofanCompilationJob,
) -> __in_out_result_deec {
    let range = __unwrap_range_7494(__first, __last);
    let result: __in_out_result_deec = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ba10(
        range.first,
        range.second,
        __unwrap_iter_125a(__out_first),
    );
    __in_out_result_deec {
        __in_: __rewrap_range_ee5f(__first, result.__in_),
        __out_: __rewrap_iter_9f7d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5a02(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __out_first: *mut *mut *mut BasicBlock,
) -> __in_out_result_217f {
    let range = __unwrap_range_3d90(__first, __last);
    let result: __in_out_result_217f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f427(
        range.first,
        range.second,
        __unwrap_iter_c747(__out_first),
    );
    __in_out_result_217f {
        __in_: __rewrap_range_38a1(__first, result.__in_),
        __out_: __rewrap_iter_287b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2d22(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __out_first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> __in_out_result_3ef7 {
    let range = __unwrap_range_2c37(__first, __last);
    let result: __in_out_result_3ef7 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_65f9(
        range.first,
        range.second,
        __unwrap_iter_f193(__out_first),
    );
    __in_out_result_3ef7 {
        __in_: __rewrap_range_9e22(__first, result.__in_),
        __out_: __rewrap_iter_7e21(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1820(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __out_first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> __in_out_result_f82d {
    let range = __unwrap_range_e6cc(__first, __last);
    let result: __in_out_result_f82d = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_a852(
        range.first,
        range.second,
        __unwrap_iter_f776(__out_first),
    );
    __in_out_result_f82d {
        __in_: __rewrap_range_9a53(__first, result.__in_),
        __out_: __rewrap_iter_553e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_dfb4(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __out_first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> __in_out_result_a75f {
    let range = __unwrap_range_af0a(__first, __last);
    let result: __in_out_result_a75f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_7af6(
        range.first,
        range.second,
        __unwrap_iter_6aa8(__out_first),
    );
    __in_out_result_a75f {
        __in_: __rewrap_range_0b17(__first, result.__in_),
        __out_: __rewrap_iter_9632(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1e9b(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __out_first: *mut *mut ControlEquivalence_DFSStackEntry,
) -> __in_out_result_4ed0 {
    let range = __unwrap_range_2fff(__first, __last);
    let result: __in_out_result_4ed0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_3ec7(
        range.first,
        range.second,
        __unwrap_iter_5720(__out_first),
    );
    __in_out_result_4ed0 {
        __in_: __rewrap_range_6852(__first, result.__in_),
        __out_: __rewrap_iter_b5bd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_968b(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __out_first: *mut *mut *mut DeoptimizationExit,
) -> __in_out_result_7934 {
    let range = __unwrap_range_ed15(__first, __last);
    let result: __in_out_result_7934 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_35da(
        range.first,
        range.second,
        __unwrap_iter_a4e7(__out_first),
    );
    __in_out_result_7934 {
        __in_: __rewrap_range_6b02(__first, result.__in_),
        __out_: __rewrap_iter_5880(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7103(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __out_first: *mut *mut EffectGraphReducer_NodeState,
) -> __in_out_result_4c46 {
    let range = __unwrap_range_39c4(__first, __last);
    let result: __in_out_result_4c46 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_3b1f5(
            range.first,
            range.second,
            __unwrap_iter_b33a(__out_first),
        );
    __in_out_result_4c46 {
        __in_: __rewrap_range_8695(__first, result.__in_),
        __out_: __rewrap_iter_7bc7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0df3(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __out_first: *mut *mut GraphReducer_NodeState,
) -> __in_out_result_ab66 {
    let range = __unwrap_range_02d8(__first, __last);
    let result: __in_out_result_ab66 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_118bd(
            range.first,
            range.second,
            __unwrap_iter_cf9e(__out_first),
        );
    __in_out_result_ab66 {
        __in_: __rewrap_range_2ea4(__first, result.__in_),
        __out_: __rewrap_iter_6011(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_22e9(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __out_first: *mut *mut Instruction,
) -> __in_out_result_eae9 {
    let range = __unwrap_range_89c8(__first, __last);
    let result: __in_out_result_eae9 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Instruction_ptr_76ab(
        range.first,
        range.second,
        __unwrap_iter_e3b7(__out_first),
    );
    __in_out_result_eae9 {
        __in_: __rewrap_range_848b(__first, result.__in_),
        __out_: __rewrap_iter_6a04(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7629(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __out_first: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    let range = __unwrap_range_d65d(__first, __last);
    let result: __in_out_result_6091 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_c66b(
        range.first,
        range.second,
        __unwrap_iter_a005(__out_first),
    );
    __in_out_result_6091 {
        __in_: __rewrap_range_87ea(__first, result.__in_),
        __out_: __rewrap_iter_c90d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9692(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __out_first: *mut *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
    let range = __unwrap_range_Node_ptr_ptr_ptr_0df0(__first, __last);
    let result: __in_out_result_Node_ptr_ptr_ptr_9dcd = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Node_ptr_ptr_Node_ptr_ptr_0(range.first, range.second, __unwrap_iter_Node_ptr_ptr_ptr_77ad(__out_first));
    __in_out_result_Node_ptr_ptr_ptr_9dcd {
        __in_: __rewrap_range_Node_ptr_ptr_ptr_4cfe(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_ptr_c13e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f39f(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __out_first: *mut *mut RepresentationSelector_NodeState,
) -> __in_out_result_4353 {
    let range = __unwrap_range_a060(__first, __last);
    let result: __in_out_result_4353 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_cc54d(
            range.first,
            range.second,
            __unwrap_iter_873e(__out_first),
        );
    __in_out_result_4353 {
        __in_: __rewrap_range_1ad2(__first, result.__in_),
        __out_: __rewrap_iter_eb87(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_035c(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __out_first: *mut *mut RpoNumber,
) -> __in_out_result_3625 {
    let range = __unwrap_range_6f24(__first, __last);
    let result: __in_out_result_3625 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_RpoNumber_ptr_RpoNumber_ptr_0(range.first, range.second, __unwrap_iter_e8c5(__out_first));
    __in_out_result_3625 {
        __in_: __rewrap_range_07d9(__first, result.__in_),
        __out_: __rewrap_iter_efeb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7500(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __out_first: *mut *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    let range = __unwrap_range_OpIndex_ptr_ptr_OpIndex_ptr_ptr(__first, __last);
    let result: __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_OpIndex_ptr_OpIndex_ptr_0(range.first, range.second, __unwrap_iter_OpIndex_ptr_ptr_7e96(__out_first));
    __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
        __in_: __rewrap_range_OpIndex_ptr_ptr_5047(__first, result.__in_),
        __out_: __rewrap_iter_OpIndex_ptr_ptr_9b78(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_79bf(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
    __out_first: *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_OpIndex_ptr {
    let range = __unwrap_range_OpIndex_ptr_OpIndex_ptr(__first, __last);
    let result: __in_out_result_OpIndex_ptr_OpIndex_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_OpIndex_OpIndex_0(range.first, range.second, __unwrap_iter_OpIndex_ptr_1faf(__out_first));
    __in_out_result_OpIndex_ptr_OpIndex_ptr {
        __in_: __rewrap_range_OpIndex_ptr_156b(__first, result.__in_),
        __out_: __rewrap_iter_OpIndex_ptr_e674(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b6f9(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __out_first: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __in_out_result_2e9b {
    let range = __unwrap_range_3036(__first, __last);
    let result: __in_out_result_2e9b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_c36a(
        range.first,
        range.second,
        __unwrap_iter_300e(__out_first),
    );
    __in_out_result_2e9b {
        __in_: __rewrap_range_f5ab(__first, result.__in_),
        __out_: __rewrap_iter_a179(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_11ec(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __out_first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __in_out_result_94b5 {
    let range = __unwrap_range_e427(__first, __last);
    let result: __in_out_result_94b5 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_398e(
        range.first,
        range.second,
        __unwrap_iter_4ec7(__out_first),
    );
    __in_out_result_94b5 {
        __in_: __rewrap_range_aad9(__first, result.__in_),
        __out_: __rewrap_iter_2286(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1d21(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __out_first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __in_out_result_c155 {
    let range = __unwrap_range_1164(__first, __last);
    let result: __in_out_result_c155 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_6f60(
        range.first,
        range.second,
        __unwrap_iter_7a72(__out_first),
    );
    __in_out_result_c155 {
        __in_: __rewrap_range_cc20(__first, result.__in_),
        __out_: __rewrap_iter_5f6d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7b2b(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __out_first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __in_out_result_e962 {
    let range = __unwrap_range_adf8(__first, __last);
    let result: __in_out_result_e962 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_fc15(
        range.first,
        range.second,
        __unwrap_iter_34ba(__out_first),
    );
    __in_out_result_e962 {
        __in_: __rewrap_range_c23c(__first, result.__in_),
        __out_: __rewrap_iter_2f38(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b4da(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __out_first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __in_out_result_68b3 {
    let range = __unwrap_range_6f54(__first, __last);
    let result: __in_out_result_68b3 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_04f4(
        range.first,
        range.second,
        __unwrap_iter_83f9(__out_first),
    );
    __in_out_result_68b3 {
        __in_: __rewrap_range_221a(__first, result.__in_),
        __out_: __rewrap_iter_cda1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_64bb(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __out_first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __in_out_result_f59a {
    let range = __unwrap_range_024a(__first, __last);
    let result: __in_out_result_f59a = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_28ff(
        range.first,
        range.second,
        __unwrap_iter_850b(__out_first),
    );
    __in_out_result_f59a {
        __in_: __rewrap_range_48a4(__first, result.__in_),
        __out_: __rewrap_iter_33c2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7e4a(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __out_first: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __in_out_result_0ea0 {
    let range = __unwrap_range_6136(__first, __last);
    let result: __in_out_result_0ea0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_5d6d(
        range.first,
        range.second,
        __unwrap_iter_c23c(__out_first),
    );
    __in_out_result_0ea0 {
        __in_: __rewrap_range_25d2(__first, result.__in_),
        __out_: __rewrap_iter_d2c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2b17(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __out_first: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __in_out_result_a235 {
    let range = __unwrap_range_2254(__first, __last);
    let result: __in_out_result_a235 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_cb4a(
        range.first,
        range.second,
        __unwrap_iter_0cd1(__out_first),
    );
    __in_out_result_a235 {
        __in_: __rewrap_range_d771(__first, result.__in_),
        __out_: __rewrap_iter_0b03(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_56ba(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __out_first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __in_out_result_8d5c {
    let range = __unwrap_range_197b(__first, __last);
    let result: __in_out_result_8d5c = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_fa0b(
        range.first,
        range.second,
        __unwrap_iter_2631(__out_first),
    );
    __in_out_result_8d5c {
        __in_: __rewrap_range_2ac3(__first, result.__in_),
        __out_: __rewrap_iter_c38b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0d6b(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __out_first: *mut *mut FieldValuesTable_SnapshotData,
) -> __in_out_result_f5a7 {
    let range = __unwrap_range_a750(__first, __last);
    let result: __in_out_result_f5a7 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_84f2(
        range.first,
        range.second,
        __unwrap_iter_bcef(__out_first),
    );
    __in_out_result_f5a7 {
        __in_: __rewrap_range_f895(__first, result.__in_),
        __out_: __rewrap_iter_353b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_37a2(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __out_first: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __in_out_result_535d {
    let range = __unwrap_range_bfde(__first, __last);
    let result: __in_out_result_535d = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SnapshotData_ptr_5382(
        range.first,
        range.second,
        __unwrap_iter_76c6(__out_first),
    );
    __in_out_result_535d {
        __in_: __rewrap_range_3771(__first, result.__in_),
        __out_: __rewrap_iter_e951(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_59e0(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> __in_out_result_b64d {
    let range = __unwrap_range_e272(__first, __last);
    let result: __in_out_result_b64d = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_8d5a(
        range.first,
        range.second,
        __unwrap_iter_45d7(__out_first),
    );
    __in_out_result_b64d {
        __in_: __rewrap_range_6949(__first, result.__in_),
        __out_: __rewrap_iter_dd83(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9d02(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> __in_out_result_2efa {
    let range = __unwrap_range_4e28(__first, __last);
    let result: __in_out_result_2efa = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_fb8b(
        range.first,
        range.second,
        __unwrap_iter_9dac(__out_first),
    );
    __in_out_result_2efa {
        __in_: __rewrap_range_af18(__first, result.__in_),
        __out_: __rewrap_iter_1728(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c3cf(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> __in_out_result_a4b9 {
    let range = __unwrap_range_f140(__first, __last);
    let result: __in_out_result_a4b9 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_66c5(
        range.first,
        range.second,
        __unwrap_iter_e1bf(__out_first),
    );
    __in_out_result_a4b9 {
        __in_: __rewrap_range_373a(__first, result.__in_),
        __out_: __rewrap_iter_556e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f9db(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __out_first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> __in_out_result_026b {
    let range = __unwrap_range_cb2c(__first, __last);
    let result: __in_out_result_026b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_40ee(
        range.first,
        range.second,
        __unwrap_iter_a4a4(__out_first),
    );
    __in_out_result_026b {
        __in_: __rewrap_range_0c4d(__first, result.__in_),
        __out_: __rewrap_iter_c14b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9438(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __out_first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> __in_out_result_3ffb {
    let range = __unwrap_range_76eb(__first, __last);
    let result: __in_out_result_3ffb = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_4a57(
        range.first,
        range.second,
        __unwrap_iter_bc6a(__out_first),
    );
    __in_out_result_3ffb {
        __in_: __rewrap_range_181c(__first, result.__in_),
        __out_: __rewrap_iter_3513(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_20a3(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __out_first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> __in_out_result_2a09 {
    let range = __unwrap_range_fd52(__first, __last);
    let result: __in_out_result_2a09 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_dd30(
        range.first,
        range.second,
        __unwrap_iter_c075(__out_first),
    );
    __in_out_result_2a09 {
        __in_: __rewrap_range_c6aa(__first, result.__in_),
        __out_: __rewrap_iter_180c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c4c6(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __out_first: *mut *mut SnapshotTableEntry_9c35,
) -> __in_out_result_a148 {
    let range = __unwrap_range_7167(__first, __last);
    let result: __in_out_result_a148 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_7803(
        range.first,
        range.second,
        __unwrap_iter_d129(__out_first),
    );
    __in_out_result_a148 {
        __in_: __rewrap_range_53b8(__first, result.__in_),
        __out_: __rewrap_iter_368d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_beb7(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> __in_out_result_e9af {
    let range = __unwrap_range_9a02(__first, __last);
    let result: __in_out_result_e9af = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_12ab(
        range.first,
        range.second,
        __unwrap_iter_613b(__out_first),
    );
    __in_out_result_e9af {
        __in_: __rewrap_range_9973(__first, result.__in_),
        __out_: __rewrap_iter_be94(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cd70(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> __in_out_result_6eed {
    let range = __unwrap_range_a26f(__first, __last);
    let result: __in_out_result_6eed = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_4a2a(
        range.first,
        range.second,
        __unwrap_iter_2525(__out_first),
    );
    __in_out_result_6eed {
        __in_: __rewrap_range_26df(__first, result.__in_),
        __out_: __rewrap_iter_b711(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2ca2(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __out_first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> __in_out_result_7d22 {
    let range = __unwrap_range_9bd6(__first, __last);
    let result: __in_out_result_7d22 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_76ea(
        range.first,
        range.second,
        __unwrap_iter_3abf(__out_first),
    );
    __in_out_result_7d22 {
        __in_: __rewrap_range_2e0e(__first, result.__in_),
        __out_: __rewrap_iter_6fa4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1381(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> __in_out_result_9723 {
    let range = __unwrap_range_a62d(__first, __last);
    let result: __in_out_result_9723 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_877e(
        range.first,
        range.second,
        __unwrap_iter_e815(__out_first),
    );
    __in_out_result_9723 {
        __in_: __rewrap_range_2a01(__first, result.__in_),
        __out_: __rewrap_iter_065f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d335(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __out_first: *mut SwitchOp_Case,
) -> __in_out_result_Case_ptr_Case_ptr {
    let range = __unwrap_range_Case_ptr_Case_ptr(__first, __last);
    let result: __in_out_result_Case_ptr_Case_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Case_Case_0(range.first, range.second, __unwrap_iter_Case_ptr_7676(__out_first));
    __in_out_result_Case_ptr_Case_ptr {
        __in_: __rewrap_range_Case_ptr_Case_ptr_Case_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Case_ptr_68b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_293e(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __out_first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> __in_out_result_215e {
    let range = __unwrap_range_5c48(__first, __last);
    let result: __in_out_result_215e = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_8283(
        range.first,
        range.second,
        __unwrap_iter_d490(__out_first),
    );
    __in_out_result_215e {
        __in_: __rewrap_range_0280(__first, result.__in_),
        __out_: __rewrap_iter_af99(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7791(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __out_first: *mut *mut *mut LoopEffects,
) -> __in_out_result_2319 {
    let range = __unwrap_range_3b56(__first, __last);
    let result: __in_out_result_2319 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_dd7e(
        range.first,
        range.second,
        __unwrap_iter_efc1(__out_first),
    );
    __in_out_result_2319 {
        __in_: __rewrap_range_437f(__first, result.__in_),
        __out_: __rewrap_iter_2b9f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ff65(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __out_first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> __in_out_result_d65c {
    let range = __unwrap_range_e57f(__first, __last);
    let result: __in_out_result_d65c = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_f631(
        range.first,
        range.second,
        __unwrap_iter_e2f9(__out_first),
    );
    __in_out_result_d65c {
        __in_: __rewrap_range_e38f(__first, result.__in_),
        __out_: __rewrap_iter_d6b2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8619(
    __first: *mut *mut ValueNode,
    __last: *mut *mut ValueNode,
    __out_first: *mut *mut ValueNode,
) -> __in_out_result_23f2 {
    let range = __unwrap_range_46cb(__first, __last);
    let result: __in_out_result_23f2 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_ValueNode_ptr_ValueNode_ptr_0(range.first, range.second, __unwrap_iter_84bc(__out_first));
    __in_out_result_23f2 {
        __in_: __rewrap_range_ebce(__first, result.__in_),
        __out_: __rewrap_iter_666b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_41f4(
    __first: *mut Interval,
    __last: *mut Interval,
    __out_first: *mut Interval,
) -> __in_out_result_Interval_ptr_Interval_ptr {
    let range = __unwrap_range_Interval_ptr_Interval_ptr(__first, __last);
    let result: __in_out_result_Interval_ptr_Interval_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Interval_Interval_0(range.first, range.second, __unwrap_iter_Interval_ptr_c99d(__out_first));
    __in_out_result_Interval_ptr_Interval_ptr {
        __in_: __rewrap_range_Interval_ptr_7698(__first, result.__in_),
        __out_: __rewrap_iter_Interval_ptr_6c2e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a814(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __out_first: *mut *mut Tree,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    let range = __unwrap_range_Tree_ptr_ptr_Tree_ptr_ptr(__first, __last);
    let result: __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Tree_ptr_Tree_ptr_0(range.first, range.second, __unwrap_iter_Tree_ptr_ptr_9357(__out_first));
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
        __in_: __rewrap_range_Tree_ptr_ptr_99f3(__first, result.__in_),
        __out_: __rewrap_iter_Tree_ptr_ptr_d128(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d770(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __out_first: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result_d763 {
    let range = __unwrap_range_e4f5(__first, __last);
    let result: __in_out_result_d763 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_5db4(
        range.first,
        range.second,
        __unwrap_iter_7d40(__out_first),
    );
    __in_out_result_d763 {
        __in_: __rewrap_range_701a(__first, result.__in_),
        __out_: __rewrap_iter_0275(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4216(
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    __out_first: *mut DeserializationUnit,
) -> __in_out_result_aa10 {
    let range = __unwrap_range_8d28(__first, __last);
    let result: __in_out_result_aa10 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_5835(
        range.first,
        range.second,
        __unwrap_iter_385b(__out_first),
    );
    __in_out_result_aa10 {
        __in_: __rewrap_range_b47a(__first, result.__in_),
        __out_: __rewrap_iter_31b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d4ec(
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    __out_first: *mut UnpublishedWasmCode,
) -> __in_out_result_59cd {
    let range = __unwrap_range_fd51(__first, __last);
    let result: __in_out_result_59cd = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1191(
        range.first,
        range.second,
        __unwrap_iter_947a(__out_first),
    );
    __in_out_result_59cd {
        __in_: __rewrap_range_a3e1(__first, result.__in_),
        __out_: __rewrap_iter_d445(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b4f4(
    __first: *mut ValueType,
    __last: *mut ValueType,
    __out_first: *mut ValueType,
) -> __in_out_result_ValueType_ptr_ValueType_ptr {
    let range = __unwrap_range_ValueType_ptr_ValueType_ptr(__first, __last);
    let result: __in_out_result_ValueType_ptr_ValueType_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_ValueType_ValueType_0(range.first, range.second, __unwrap_iter_ValueType_ptr_e31a(__out_first));
    __in_out_result_ValueType_ptr_ValueType_ptr {
        __in_: __rewrap_range_ValueType_ptr_4084(__first, result.__in_),
        __out_: __rewrap_iter_ValueType_ptr_fa87(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b38f(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
    __out_first: *mut *mut WasmCode,
) -> __in_out_result_WasmCode_ptr_ptr_36d3 {
    let range = __unwrap_range_WasmCode_ptr_ptr_11f0(__first, __last);
    let result: __in_out_result_WasmCode_ptr_ptr_36d3 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_WasmCode_ptr_WasmCode_ptr_0(range.first, range.second, __unwrap_iter_WasmCode_ptr_ptr_5870(__out_first));
    __in_out_result_WasmCode_ptr_ptr_36d3 {
        __in_: __rewrap_range_WasmCode_ptr_ptr_4b25(__first, result.__in_),
        __out_: __rewrap_iter_WasmCode_ptr_ptr_4c24(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3f78(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __out_first: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    let range = __unwrap_range_89bd(__first, __last);
    let result: __in_out_result_4fb4 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_7484(
        range.first,
        range.second,
        __unwrap_iter_8bec(__out_first),
    );
    __in_out_result_4fb4 {
        __in_: __rewrap_range_5fee(__first, result.__in_),
        __out_: __rewrap_iter_53ee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c180(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __out_first: *mut *mut State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    let range = __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_0fcc7(__first, __last);
    let result: __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b =
        rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
            .__Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_e8caa(
                range.first,
                range.second,
                __unwrap_iter_State_ptr_ptr_7886(__out_first),
            );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
        __in_: __rewrap_range_State_ptr_ptr_70a9(__first, result.__in_),
        __out_: __rewrap_iter_State_ptr_ptr_01ca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8206(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __out_first: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> __in_out_result_391a {
    let range = __unwrap_range_2c65(__first, __last);
    let result: __in_out_result_391a = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_CachedScript_ptr_71df(
        range.first,
        range.second,
        __unwrap_iter_749a(__out_first),
    );
    __in_out_result_391a {
        __in_: __rewrap_range_a790(__first, result.__in_),
        __out_: __rewrap_iter_7bc2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e71d(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
    __out_first: *mut *mut Formatter_State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
    let range = __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_e98be(__first, __last);
    let result: __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_59be8(
            range.first,
            range.second,
            __unwrap_iter_State_ptr_ptr_2f75(__out_first),
        );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_c8acd {
        __in_: __rewrap_range_State_ptr_ptr_f999(__first, result.__in_),
        __out_: __rewrap_iter_State_ptr_ptr_9c8e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4910(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
    __out_first: *mut *mut BasePage,
) -> __in_out_result_BasePage_ptr_ptr_b9d9 {
    let range = __unwrap_range_BasePage_ptr_ptr_b646(__first, __last);
    let result: __in_out_result_BasePage_ptr_ptr_b9d9 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_BasePage_ptr_BasePage_ptr_0(range.first, range.second, __unwrap_iter_BasePage_ptr_ptr_bf0f(__out_first));
    __in_out_result_BasePage_ptr_ptr_b9d9 {
        __in_: __rewrap_range_BasePage_ptr_ptr_afb7(__first, result.__in_),
        __out_: __rewrap_iter_BasePage_ptr_ptr_ff60(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e67b(
    __first: *mut BasicPersistent_MicrotaskQueue_1c92,
    __last: *mut BasicPersistent_MicrotaskQueue_1c92,
    __out_first: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> __in_out_result_85a9 {
    let range = __unwrap_range_c9f1(__first, __last);
    let result: __in_out_result_85a9 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b986(
        range.first,
        range.second,
        __unwrap_iter_42c4(__out_first),
    );
    __in_out_result_85a9 {
        __in_: __rewrap_range_5b46(__first, result.__in_),
        __out_: __rewrap_iter_948e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_851a(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
    __out_first: *mut *mut HeapBase,
) -> __in_out_result_HeapBase_ptr_ptr_096a {
    let range = __unwrap_range_HeapBase_ptr_ptr_7693(__first, __last);
    let result: __in_out_result_HeapBase_ptr_ptr_096a = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_HeapBase_ptr_HeapBase_ptr_0(range.first, range.second, __unwrap_iter_HeapBase_ptr_ptr_6fe0(__out_first));
    __in_out_result_HeapBase_ptr_ptr_096a {
        __in_: __rewrap_range_HeapBase_ptr_ptr_c038(__first, result.__in_),
        __out_: __rewrap_iter_HeapBase_ptr_ptr_6f74(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b449(
    __first: *mut *mut MoveListener,
    __last: *mut *mut MoveListener,
    __out_first: *mut *mut MoveListener,
) -> __in_out_result_be2c {
    let range = __unwrap_range_7c4c(__first, __last);
    let result: __in_out_result_be2c = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_MoveListener_ptr_a34e(
        range.first,
        range.second,
        __unwrap_iter_927a(__out_first),
    );
    __in_out_result_be2c {
        __in_: __rewrap_range_f219(__first, result.__in_),
        __out_: __rewrap_iter_03cb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d8dd(
    __first: *mut PreFinalizer,
    __last: *mut PreFinalizer,
    __out_first: *mut PreFinalizer,
) -> __in_out_result_PreFinalizer_ptr_92f9 {
    let range = __unwrap_range_PreFinalizer_ptr_293a(__first, __last);
    let result: __in_out_result_PreFinalizer_ptr_92f9 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_PreFinalizer_PreFinalizer_0(range.first, range.second, __unwrap_iter_PreFinalizer_ptr_ffa8(__out_first));
    __in_out_result_PreFinalizer_ptr_92f9 {
        __in_: __rewrap_range_PreFinalizer_ptr_8837(__first, result.__in_),
        __out_: __rewrap_iter_PreFinalizer_ptr_3ee6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8d92(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
    __out_first: *mut *mut StatsCollector_AllocationObserver,
) -> __in_out_result_e9ea {
    let range = __unwrap_range_3140(__first, __last);
    let result: __in_out_result_e9ea = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_d4b9(
        range.first,
        range.second,
        __unwrap_iter_cb76(__out_first),
    );
    __in_out_result_e9ea {
        __in_: __rewrap_range_4a0f(__first, result.__in_),
        __out_: __rewrap_iter_8743(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_af8c(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __out_first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> __in_out_result_ebd2 {
    let range = __unwrap_range_b355(__first, __last);
    let result: __in_out_result_ebd2 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2f0a(
        range.first,
        range.second,
        __unwrap_iter_5e56(__out_first),
    );
    __in_out_result_ebd2 {
        __in_: __rewrap_range_e772(__first, result.__in_),
        __out_: __rewrap_iter_8c35(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c22f(
    __first: *mut f64,
    __last: *mut f64,
    __out_first: *mut f64,
) -> __in_out_result_f64_ptr_f64_ptr {
    let range = __unwrap_range_f64_ptr_f64_ptr(__first, __last);
    let result: __in_out_result_f64_ptr_f64_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f64_f64_0(
        range.first,
        range.second,
        __unwrap_iter_f64_ptr_78d3(__out_first),
    );
    __in_out_result_f64_ptr_f64_ptr {
        __in_: __rewrap_range_f64_ptr_f64_ptr_f64_ptr(__first, result.__in_),
        __out_: __rewrap_iter_f64_ptr_f64_ptr_3aa2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4c18(
    __first: *mut f32,
    __last: *mut f32,
    __out_first: *mut f32,
) -> __in_out_result_f32_ptr_f32_ptr {
    let range = __unwrap_range_f32_ptr_f32_ptr(__first, __last);
    let result: __in_out_result_f32_ptr_f32_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f32_f32_0(
        range.first,
        range.second,
        __unwrap_iter_f32_ptr_c86e(__out_first),
    );
    __in_out_result_f32_ptr_f32_ptr {
        __in_: __rewrap_range_f32_ptr_f32_ptr_f32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_f32_ptr_f32_ptr_a995(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f55f(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __out_first: *mut *mut i32,
) -> __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
    let range = __unwrap_range_i32_ptr_ptr_i32_ptr_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_ptr_i32_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_i32_ptr_i32_ptr_0(range.first, range.second, __unwrap_iter_i32_ptr_ptr_7e1d(__out_first));
    __in_out_result_i32_ptr_ptr_i32_ptr_ptr {
        __in_: __rewrap_range_i32_ptr_ptr_6a77(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_ptr_27c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_64c2(
    __first: *mut i32,
    __last: *mut i32,
    __out_first: *mut i32,
) -> __in_out_result_i32_ptr_i32_ptr {
    let range = __unwrap_range_i32_ptr_i32_ptr(__first, __last);
    let result: __in_out_result_i32_ptr_i32_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_i32_i32_0(
        range.first,
        range.second,
        __unwrap_iter_i32_ptr_75bc(__out_first),
    );
    __in_out_result_i32_ptr_i32_ptr {
        __in_: __rewrap_range_i32_ptr_i32_ptr_i32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_i32_ptr_i32_ptr_1eb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e512(
    __first: __deque_iterator_fe89,
    __last: __deque_iterator_fe89,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result_cb83 {
    let range = __unwrap_range_82d1(__first, __last);
    let result: __in_out_result_cb83 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b94c(
        range.first,
        range.second,
        __unwrap_iter_366b(__out_first),
    );
    __in_out_result_cb83 {
        __in_: __rewrap_range_d445(__first, result.__in_),
        __out_: __rewrap_iter_24f8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f954(
    __first: __deque_iterator_31f5,
    __last: __deque_iterator_31f5,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result_7f9c {
    let range = __unwrap_range_e995(__first, __last);
    let result: __in_out_result_7f9c = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f0f5(
        range.first,
        range.second,
        __unwrap_iter_147e(__out_first),
    );
    __in_out_result_7f9c {
        __in_: __rewrap_range_a805(__first, result.__in_),
        __out_: __rewrap_iter_f603(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_81c3(
    __first: *mut *mut __state_i8,
    __last: *mut *mut __state_i8,
    __out_first: *mut *mut __state_i8,
) -> __in_out_result_c4be {
    let range = __unwrap_range_47f5(__first, __last);
    let result: __in_out_result_c4be = rt::zeroed!(__move_impl__ClassicAlgPolicy).call___state_i8_ptr___state_i8_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_8e94(__out_first),
    );
    __in_out_result_c4be {
        __in_: __rewrap_range_5c23(__first, result.__in_),
        __out_: __rewrap_iter_99dd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e10e(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
    __out_first: __wrap_iter_CaseInfo_ptr,
) -> __in_out_result_c35e {
    let range = __unwrap_range_d308(__first, __last);
    let result: __in_out_result_CaseInfo_ptr_CaseInfo_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_CaseInfo_CaseInfo_0(range.first, range.second, __unwrap_iter_800a(__out_first));
    __in_out_result_c35e {
        __in_: __rewrap_range_2e13(__first, result.__in_),
        __out_: __rewrap_iter_909e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_35bc(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
    __out_first: __wrap_iter_WasmExport_ptr,
) -> __in_out_result_5596 {
    let range = __unwrap_range_4be7(__first, __last);
    let result: __in_out_result_WasmExport_ptr_WasmExport_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_WasmExport_WasmExport_0(range.first, range.second, __unwrap_iter_739e(__out_first));
    __in_out_result_5596 {
        __in_: __rewrap_range_166e(__first, result.__in_),
        __out_: __rewrap_iter_efb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bcb0(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __out_first: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> __in_out_result_16f0 {
    let range = __unwrap_range_f98a(__first, __last);
    let result: __in_out_result_16f0 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_7e10(
        range.first,
        range.second,
        __unwrap_iter_6075(__out_first),
    );
    __in_out_result_16f0 {
        __in_: __rewrap_range_4261(__first, result.__in_),
        __out_: __rewrap_iter_b0f7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1fea(
    __first: *mut pair_i32_usize,
    __last: *mut pair_i32_usize,
    __out_first: *mut pair_i32_usize,
) -> __in_out_result_96a3 {
    let range = __unwrap_range_6a2d(__first, __last);
    let result: __in_out_result_96a3 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_02a5(
        range.first,
        range.second,
        __unwrap_iter_0774(__out_first),
    );
    __in_out_result_96a3 {
        __in_: __rewrap_range_f996(__first, result.__in_),
        __out_: __rewrap_iter_4088(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_156a(
    __first: *mut pair_i32_Node_ptr,
    __last: *mut pair_i32_Node_ptr,
    __out_first: *mut pair_i32_Node_ptr,
) -> __in_out_result_2730 {
    let range = __unwrap_range_d311(__first, __last);
    let result: __in_out_result_2730 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_46be(
        range.first,
        range.second,
        __unwrap_iter_a9e0(__out_first),
    );
    __in_out_result_2730 {
        __in_: __rewrap_range_9e1b(__first, result.__in_),
        __out_: __rewrap_iter_4865(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b934(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
    __out_first: *mut *mut pair_i32_V8StackTraceId,
) -> __in_out_result_d8d4 {
    let range = __unwrap_range_f2b3(__first, __last);
    let result: __in_out_result_d8d4 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2d8c(
        range.first,
        range.second,
        __unwrap_iter_32b2(__out_first),
    );
    __in_out_result_d8d4 {
        __in_: __rewrap_range_4080(__first, result.__in_),
        __out_: __rewrap_iter_6c09(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7fa9(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
    __out_first: __wrap_iter_0d59,
) -> __in_out_result_059a {
    let range = __unwrap_range_c895(__first, __last);
    let result: __in_out_result_87c7 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_38da(
        range.first,
        range.second,
        __unwrap_iter_d28b(__out_first),
    );
    __in_out_result_059a {
        __in_: __rewrap_range_a6e0(__first, result.__in_),
        __out_: __rewrap_iter_0a74(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_48f0(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __out_first: __wrap_iter_ed40,
) -> __in_out_result_0abd {
    let range = __unwrap_range_097d(__first, __last);
    let result: __in_out_result_0387 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_539e(
        range.first,
        range.second,
        __unwrap_iter_a0b0(__out_first),
    );
    __in_out_result_0abd {
        __in_: __rewrap_range_4014(__first, result.__in_),
        __out_: __rewrap_iter_0334(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b82b(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
    __out_first: *mut pair_span_const_u8_f2cd,
) -> __in_out_result_0387 {
    let range = __unwrap_range_097d(__first, __last);
    let result: __in_out_result_0387 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_539e(
        range.first,
        range.second,
        __unwrap_iter_05b5(__out_first),
    );
    __in_out_result_0387 {
        __in_: __rewrap_range_4014(__first, result.__in_),
        __out_: __rewrap_iter_db20(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fdfb(
    __first: *mut __Cr_pair_fn_void_ptr_0232b,
    __last: *mut __Cr_pair_fn_void_ptr_0232b,
    __out_first: *mut __Cr_pair_fn_void_ptr_0232b,
) -> __in_out_result_b60e {
    let range = __unwrap_range_6451(__first, __last);
    let result: __in_out_result_b60e = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_209d(
        range.first,
        range.second,
        __unwrap_iter_f5a4(__out_first),
    );
    __in_out_result_b60e {
        __in_: __rewrap_range_243c(__first, result.__in_),
        __out_: __rewrap_iter_6dfd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c4dc(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
    __out_first: *mut *mut pair_usize_usize,
) -> __in_out_result_947e {
    let range = __unwrap_range_bdf1(__first, __last);
    let result: __in_out_result_947e = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_7e7b(
        range.first,
        range.second,
        __unwrap_iter_eec3(__out_first),
    );
    __in_out_result_947e {
        __in_: __rewrap_range_b8a2(__first, result.__in_),
        __out_: __rewrap_iter_725c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_aef9(
    __first: *mut pair_InstanceType_MapRef,
    __last: *mut pair_InstanceType_MapRef,
    __out_first: *mut pair_InstanceType_MapRef,
) -> __in_out_result_e21d {
    let range = __unwrap_range_ae5a(__first, __last);
    let result: __in_out_result_e21d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9d53(
        range.first,
        range.second,
        __unwrap_iter_38fc(__out_first),
    );
    __in_out_result_e21d {
        __in_: __rewrap_range_00e4(__first, result.__in_),
        __out_: __rewrap_iter_cf5e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fcde(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
    __out_first: *mut *mut pair_Tagged_String__i32,
) -> __in_out_result_e60d {
    let range = __unwrap_range_485c(__first, __last);
    let result: __in_out_result_e60d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_6c54(
        range.first,
        range.second,
        __unwrap_iter_5132(__out_first),
    );
    __in_out_result_e60d {
        __in_: __rewrap_range_819b(__first, result.__in_),
        __out_: __rewrap_iter_7828(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b5a0(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
    __out_first: *mut *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_80c2 {
    let range = __unwrap_range_f881(__first, __last);
    let result: __in_out_result_80c2 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e04c(
        range.first,
        range.second,
        __unwrap_iter_f9cb(__out_first),
    );
    __in_out_result_80c2 {
        __in_: __rewrap_range_bcda(__first, result.__in_),
        __out_: __rewrap_iter_9f54(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3f2f(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __out_first: __deque_iterator_fe89,
) -> __in_out_result_8d70 {
    let range = __unwrap_range_2207(__first, __last);
    let result: __in_out_result_8d70 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_cc83(
        range.first,
        range.second,
        __unwrap_iter_366b(__out_first),
    );
    __in_out_result_8d70 {
        __in_: __rewrap_range_8d36(__first, result.__in_),
        __out_: __rewrap_iter_24f8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0787(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
    __out_first: *mut pair_Nestability_unique_ptr_Task,
) -> __in_out_result_6aa4 {
    let range = __unwrap_range_2207(__first, __last);
    let result: __in_out_result_6aa4 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2055(
        range.first,
        range.second,
        __unwrap_iter_8303(__out_first),
    );
    __in_out_result_6aa4 {
        __in_: __rewrap_range_8d36(__first, result.__in_),
        __out_: __rewrap_iter_659f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_02f5(
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
    __out_first: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> __in_out_result_3c26 {
    let range = __unwrap_range_0323(__first, __last);
    let result: __in_out_result_3c26 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_60fc(
        range.first,
        range.second,
        __unwrap_iter_76ec(__out_first),
    );
    __in_out_result_3c26 {
        __in_: __rewrap_range_742a(__first, result.__in_),
        __out_: __rewrap_iter_efac(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6668(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __out_first: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_82af {
    let range = __unwrap_range_6988(__first, __last);
    let result: __in_out_result_82af = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_57f8(
        range.first,
        range.second,
        __unwrap_iter_ac75(__out_first),
    );
    __in_out_result_82af {
        __in_: __rewrap_range_a813(__first, result.__in_),
        __out_: __rewrap_iter_2481(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6aeb(
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
    __out_first: *mut __Cr_pair_fn_void_ptr_77475,
) -> __in_out_result_5414 {
    let range = __unwrap_range_590f(__first, __last);
    let result: __in_out_result_5414 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2db0(
        range.first,
        range.second,
        __unwrap_iter_4bb7(__out_first),
    );
    __in_out_result_5414 {
        __in_: __rewrap_range_def5(__first, result.__in_),
        __out_: __rewrap_iter_2f0e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ff04(
    __first: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last: reverse_iterator_pair_i32_Node_ptr_ptr,
    __out_first: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> __in_out_result_cb6d {
    let range = __unwrap_range_4bb3(__first, __last);
    let result: __in_out_result_cb6d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2721(
        range.first,
        range.second,
        __unwrap_iter_a850(__out_first),
    );
    __in_out_result_cb6d {
        __in_: __rewrap_range_7b09(__first, result.__in_),
        __out_: __rewrap_iter_3e94(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_06df(
    __first: reverse_iterator_1bb5,
    __last: reverse_iterator_1bb5,
    __out_first: reverse_iterator_542c,
) -> __in_out_result_02b8 {
    let range = __unwrap_range_7f8a(__first, __last);
    let result: __in_out_result_02b8 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_44a2(
        range.first,
        range.second,
        __unwrap_iter_0cf2(__out_first),
    );
    __in_out_result_02b8 {
        __in_: __rewrap_range_43f7(__first, result.__in_),
        __out_: __rewrap_iter_5dee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_94af(
    __first: reverse_iterator_ca97,
    __last: reverse_iterator_ca97,
    __out_first: reverse_iterator_f23d,
) -> __in_out_result_08ad {
    let range = __unwrap_range_0672(__first, __last);
    let result: __in_out_result_08ad = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_1404(
        range.first,
        range.second,
        __unwrap_iter_427f(__out_first),
    );
    __in_out_result_08ad {
        __in_: __rewrap_range_2342(__first, result.__in_),
        __out_: __rewrap_iter_1829(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_16f1(
    __first: reverse_iterator_CaseInfo_ptr,
    __last: reverse_iterator_CaseInfo_ptr,
    __out_first: reverse_iterator___wrap_iter_CaseInfo_ptr,
) -> __in_out_result_bf79 {
    let range = __unwrap_range_1d2f(__first, __last);
    let result: __in_out_result_bf79 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_bbe1(
        range.first,
        range.second,
        __unwrap_iter_f3c8(__out_first),
    );
    __in_out_result_bf79 {
        __in_: __rewrap_range_d739(__first, result.__in_),
        __out_: __rewrap_iter_86dd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_68dc(
    __first: reverse_iterator_Case_ptr,
    __last: reverse_iterator_Case_ptr,
    __out_first: reverse_iterator_Case_ptr,
) -> __in_out_result_9038 {
    let range = __unwrap_range_d1c2(__first, __last);
    let result: __in_out_result_9038 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_3f62(
        range.first,
        range.second,
        __unwrap_iter_e659(__out_first),
    );
    __in_out_result_9038 {
        __in_: __rewrap_range_9627(__first, result.__in_),
        __out_: __rewrap_iter_51fc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0261(
    __first: reverse_iterator_Tree_ptr_ptr,
    __last: reverse_iterator_Tree_ptr_ptr,
    __out_first: reverse_iterator_Tree_ptr_ptr,
) -> __in_out_result_5f1b {
    let range = __unwrap_range_d200(__first, __last);
    let result: __in_out_result_5f1b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ae8c(
        range.first,
        range.second,
        __unwrap_iter_a5ad(__out_first),
    );
    __in_out_result_5f1b {
        __in_: __rewrap_range_ab94(__first, result.__in_),
        __out_: __rewrap_iter_3981(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1afd(
    __first: reverse_iterator_WasmExport_ptr,
    __last: reverse_iterator_WasmExport_ptr,
    __out_first: reverse_iterator___wrap_iter_WasmExport_ptr,
) -> __in_out_result_84bb {
    let range = __unwrap_range_88ea(__first, __last);
    let result: __in_out_result_84bb = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_3259(
        range.first,
        range.second,
        __unwrap_iter_f459(__out_first),
    );
    __in_out_result_84bb {
        __in_: __rewrap_range_16da(__first, result.__in_),
        __out_: __rewrap_iter_1e9b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c2f4(
    __first: *mut shared_ptr_StackFrame,
    __last: *mut shared_ptr_StackFrame,
    __out_first: *mut shared_ptr_StackFrame,
) -> __in_out_result_bb94 {
    let range = __unwrap_range_3af8(__first, __last);
    let result: __in_out_result_bb94 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_179f(
        range.first,
        range.second,
        __unwrap_iter_75ac(__out_first),
    );
    __in_out_result_bb94 {
        __in_: __rewrap_range_3c6f(__first, result.__in_),
        __out_: __rewrap_iter_357a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8dc6(
    __first: *mut string,
    __last: *mut string,
    __out_first: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    let range = __unwrap_range_string_ptr_string_ptr(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_44_05b98(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_a0a5(__out_first),
        );
    __in_out_result_string_ptr_string_ptr {
        __in_: __rewrap_range_string_ptr_string_ptr_string_ptr(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_6f15(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c287(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
    __out_first: *mut tuple_ValueNode_ptr_i32,
) -> __in_out_result_cb32 {
    let range = __unwrap_range_25e0(__first, __last);
    let result: __in_out_result_cb32 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ead3(
        range.first,
        range.second,
        __unwrap_iter_ed7a(__out_first),
    );
    __in_out_result_cb32 {
        __in_: __rewrap_range_1f18(__first, result.__in_),
        __out_: __rewrap_iter_34a7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b47e(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
    __out_first: *mut unique_ptr_array_PersistentNode_256,
) -> __in_out_result_dea6 {
    let range = __unwrap_range_412f(__first, __last);
    let result: __in_out_result_dea6 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ecdd(
        range.first,
        range.second,
        __unwrap_iter_d2c3(__out_first),
    );
    __in_out_result_dea6 {
        __in_: __rewrap_range_c3b8(__first, result.__in_),
        __out_: __rewrap_iter_e30a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5efb(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
    __out_first: *mut *mut unique_ptr_IdleTask,
) -> __in_out_result_99ce {
    let range = __unwrap_range_c789(__first, __last);
    let result: __in_out_result_99ce = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_24ff(
        range.first,
        range.second,
        __unwrap_iter_6a0c(__out_first),
    );
    __in_out_result_99ce {
        __in_: __rewrap_range_bf23_unique_ptr_IdleTask_ptr_ptr(__first, result.__in_),
        __out_: __rewrap_iter_3bee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_adfc(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
    __out_first: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> __in_out_result_001b {
    let range = __unwrap_range_2210(__first, __last);
    let result: __in_out_result_001b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_3c89(
        range.first,
        range.second,
        __unwrap_iter_d1f3(__out_first),
    );
    __in_out_result_001b {
        __in_: __rewrap_range_de0f(__first, result.__in_),
        __out_: __rewrap_iter_49b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e8ed(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
    __out_first: *mut unique_ptr_CpuProfile,
) -> __in_out_result_267c {
    let range = __unwrap_range_5308(__first, __last);
    let result: __in_out_result_267c = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0752(
        range.first,
        range.second,
        __unwrap_iter_f9a7(__out_first),
    );
    __in_out_result_267c {
        __in_: __rewrap_range_bf23(__first, result.__in_),
        __out_: __rewrap_iter_981f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b30f(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
    __out_first: *mut unique_ptr_HeapSnapshot,
) -> __in_out_result_0737 {
    let range = __unwrap_range_8587(__first, __last);
    let result: __in_out_result_0737 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_40a0(
        range.first,
        range.second,
        __unwrap_iter_cf6c(__out_first),
    );
    __in_out_result_0737 {
        __in_: __rewrap_range_a276(__first, result.__in_),
        __out_: __rewrap_iter_e653(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cebd(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
    __out_first: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> __in_out_result_67e9 {
    let range = __unwrap_range_0bec(__first, __last);
    let result: __in_out_result_67e9 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9e14(
        range.first,
        range.second,
        __unwrap_iter_f2b9(__out_first),
    );
    __in_out_result_67e9 {
        __in_: __rewrap_range_1c2f(__first, result.__in_),
        __out_: __rewrap_iter_0f82(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0934(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
    __out_first: *mut *mut unique_ptr_DelayedEventBase,
) -> __in_out_result_ef91 {
    let range = __unwrap_range_ebe8(__first, __last);
    let result: __in_out_result_ef91 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_1a86(
        range.first,
        range.second,
        __unwrap_iter_d0e3(__out_first),
    );
    __in_out_result_ef91 {
        __in_: __rewrap_range_3687(__first, result.__in_),
        __out_: __rewrap_iter_2b69(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_48a6(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
    __out_first: *mut unique_ptr_CompilationEventCallback,
) -> __in_out_result_f299 {
    let range = __unwrap_range_f111(__first, __last);
    let result: __in_out_result_f299 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0987(
        range.first,
        range.second,
        __unwrap_iter_bb07(__out_first),
    );
    __in_out_result_f299 {
        __in_: __rewrap_range_31ea(__first, result.__in_),
        __out_: __rewrap_iter_296f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_acd6(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
    __out_first: *mut *mut unique_ptr_V8ConsoleMessage,
) -> __in_out_result_06da {
    let range = __unwrap_range_afe4(__first, __last);
    let result: __in_out_result_06da = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e98f(
        range.first,
        range.second,
        __unwrap_iter_b8ed(__out_first),
    );
    __in_out_result_06da {
        __in_: __rewrap_range_a4ca(__first, result.__in_),
        __out_: __rewrap_iter_e5bd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_373d(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
    __out_first: *mut unique_ptr_Inspectable,
) -> __in_out_result_25de {
    let range = __unwrap_range_c5c8(__first, __last);
    let result: __in_out_result_25de = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e5d8(
        range.first,
        range.second,
        __unwrap_iter_4c14(__out_first),
    );
    __in_out_result_25de {
        __in_: __rewrap_range_2d38(__first, result.__in_),
        __out_: __rewrap_iter_bc31(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6113(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
    __out_first: *mut *mut vector_DeserializationUnit,
) -> __in_out_result_f9b0 {
    let range = __unwrap_range_a584(__first, __last);
    let result: __in_out_result_f9b0 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8e6b(
        range.first,
        range.second,
        __unwrap_iter_7ba2(__out_first),
    );
    __in_out_result_f9b0 {
        __in_: __rewrap_range_3aa7(__first, result.__in_),
        __out_: __rewrap_iter_524d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d771(
    __first: *mut u32,
    __last: *mut u32,
    __out_first: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    let range = __unwrap_range_u32_ptr_u32_ptr(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_u32_u32_0(
        range.first,
        range.second,
        __unwrap_iter_u32_ptr_9efb(__out_first),
    );
    __in_out_result_u32_ptr_u32_ptr {
        __in_: __rewrap_range_u32_ptr_u32_ptr_u32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u32_ptr_u32_ptr_7e41(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_29d5(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
    __out_first: *mut *mut usize,
) -> __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
    let range = __unwrap_range_usize_ptr_ptr_usize_ptr_ptr(__first, __last);
    let result: __in_out_result_usize_ptr_ptr_usize_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_usize_ptr_usize_ptr_0(range.first, range.second, __unwrap_iter_usize_ptr_ptr_112e(__out_first));
    __in_out_result_usize_ptr_ptr_usize_ptr_ptr {
        __in_: __rewrap_range_usize_ptr_ptr_ae78(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_ptr_fdbd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2d9e(
    __first: *mut usize,
    __last: *mut usize,
    __out_first: *mut usize,
) -> __in_out_result_usize_ptr_usize_ptr {
    let range = __unwrap_range_usize_ptr_usize_ptr(__first, __last);
    let result: __in_out_result_usize_ptr_usize_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_usize_usize_0(
        range.first,
        range.second,
        __unwrap_iter_usize_ptr_4586(__out_first),
    );
    __in_out_result_usize_ptr_usize_ptr {
        __in_: __rewrap_range_usize_ptr_usize_ptr_usize_ptr(__first, result.__in_),
        __out_: __rewrap_iter_usize_ptr_52c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1ca3(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
    __out_first: *mut *mut AllocationProfile_Node,
) -> __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
    let range = __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_f84f6(__first, __last);
    let result: __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_10_83e01(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_eb0f(__out_first),
        );
    __Cr___in_out_result_Node_ptr_ptr_Node_ptr_ptr_feb68 {
        __in_: __rewrap_range_Node_ptr_ptr_2a82(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_d37e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cea3(
    __first: *mut AddressRegion,
    __last: *mut AddressRegion,
    __out_first: *mut AddressRegion,
) -> __in_out_result_0c40 {
    let range = __unwrap_range_707d(__first, __last);
    let result: __in_out_result_0c40 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_AddressRegion_AddressRegion_0(
        range.first,
        range.second,
        __unwrap_iter_eeaa(__out_first),
    );
    __in_out_result_0c40 {
        __in_: __rewrap_range_51d9(__first, result.__in_),
        __out_: __rewrap_iter_e2ae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a0a6(
    __first: *mut AllocationCounter_AllocationObserverCounter,
    __last: *mut AllocationCounter_AllocationObserverCounter,
    __out_first: *mut AllocationCounter_AllocationObserverCounter,
) -> __in_out_result_0264 {
    let range = __unwrap_range_5d60(__first, __last);
    let result: __in_out_result_0264 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_1c50(
        range.first,
        range.second,
        __unwrap_iter_0c4d(__out_first),
    );
    __in_out_result_0264 {
        __in_: __rewrap_range_d99e(__first, result.__in_),
        __out_: __rewrap_iter_4537(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4d9a(
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
    __out_first: *mut *mut Cluster,
) -> __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr {
    let range = __unwrap_range_Cluster_ptr_ptr_Cluster_ptr_ptr(__first, __last);
    let result: __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Cluster_ptr_Cluster_ptr_0(range.first, range.second, __unwrap_iter_Cluster_ptr_ptr_0ac9(__out_first));
    __in_out_result_Cluster_ptr_ptr_Cluster_ptr_ptr {
        __in_: __rewrap_range_Cluster_ptr_ptr_8b31(__first, result.__in_),
        __out_: __rewrap_iter_Cluster_ptr_ptr_5ab2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9ea1(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
    __out_first: *mut *mut CpuProfile_SampleInfo,
) -> __in_out_result_d0bc {
    let range = __unwrap_range_f15b(__first, __last);
    let result: __in_out_result_d0bc = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SampleInfo_ptr_SampleInfo_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_c79b(__out_first),
    );
    __in_out_result_d0bc {
        __in_: __rewrap_range_9e3a(__first, result.__in_),
        __out_: __rewrap_iter_a303(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_774e(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
    __out_first: *mut *mut DeoptimizationLiteral,
) -> __in_out_result_40ad {
    let range = __unwrap_range_b1e5(__first, __last);
    let result: __in_out_result_40ad = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8040(
        range.first,
        range.second,
        __unwrap_iter_f3ea(__out_first),
    );
    __in_out_result_40ad {
        __in_: __rewrap_range_cf37(__first, result.__in_),
        __out_: __rewrap_iter_fa5d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f51e(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
    __out_first: *mut FrameSummary,
) -> __in_out_result_FrameSummary_ptr_993d {
    let range = __unwrap_range_FrameSummary_ptr_b2d8(__first, __last);
    let result: __in_out_result_FrameSummary_ptr_993d = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_FrameSummary_ptr_567b(range.first, range.second, __unwrap_iter_FrameSummary_ptr_658b(__out_first));
    __in_out_result_FrameSummary_ptr_993d {
        __in_: __rewrap_range_FrameSummary_ptr_deeb(__first, result.__in_),
        __out_: __rewrap_iter_FrameSummary_ptr_568d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e2e7(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
    __out_first: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> __in_out_result_fc06 {
    let range = __unwrap_range_a6a1(__first, __last);
    let result: __in_out_result_fc06 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2743(
        range.first,
        range.second,
        __unwrap_iter_4fe8(__out_first),
    );
    __in_out_result_fc06 {
        __in_: __rewrap_range_ea88(__first, result.__in_),
        __out_: __rewrap_iter_b6fe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_72c7(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
    __out_first: *mut *mut Handle_TrustedObject,
) -> __in_out_result_b88b {
    let range = __unwrap_range_f340(__first, __last);
    let result: __in_out_result_b88b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_50e5(
        range.first,
        range.second,
        __unwrap_iter_843f(__out_first),
    );
    __in_out_result_b88b {
        __in_: __rewrap_range_fbcb(__first, result.__in_),
        __out_: __rewrap_iter_a43f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cdd5(
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __out_first: *mut *mut HeapEntry,
) -> __in_out_result_9b12 {
    let range = __unwrap_range_489f(__first, __last);
    let result: __in_out_result_9b12 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_HeapEntry_ptr_HeapEntry_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_4575(__out_first),
    );
    __in_out_result_9b12 {
        __in_: __rewrap_range_f2e6(__first, result.__in_),
        __out_: __rewrap_iter_f94b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6f65(
    __first: *mut *mut HeapGraphEdge,
    __last: *mut *mut HeapGraphEdge,
    __out_first: *mut *mut HeapGraphEdge,
) -> __in_out_result_e4d9 {
    let range = __unwrap_range_b8d0(__first, __last);
    let result: __in_out_result_e4d9 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8024(
        range.first,
        range.second,
        __unwrap_iter_b1ca(__out_first),
    );
    __in_out_result_e4d9 {
        __in_: __rewrap_range_0d6d(__first, result.__in_),
        __out_: __rewrap_iter_4443(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e18f(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
    __out_first: *mut *mut HeapObjectAllocationTracker,
) -> __in_out_result_efff {
    let range = __unwrap_range_be71(__first, __last);
    let result: __in_out_result_efff = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_6f65(
        range.first,
        range.second,
        __unwrap_iter_4cb0(__out_first),
    );
    __in_out_result_efff {
        __in_: __rewrap_range_4207(__first, result.__in_),
        __out_: __rewrap_iter_15cd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cd2b(
    __first: *mut HeapObjectsMap_EntryInfo,
    __last: *mut HeapObjectsMap_EntryInfo,
    __out_first: *mut HeapObjectsMap_EntryInfo,
) -> __in_out_result_EntryInfo_ptr_EntryInfo_ptr {
    let range = __unwrap_range_EntryInfo_ptr_EntryInfo_ptr(__first, __last);
    let result: __in_out_result_EntryInfo_ptr_EntryInfo_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_EntryInfo_EntryInfo_0(range.first, range.second, __unwrap_iter_EntryInfo_ptr_4ca0(__out_first));
    __in_out_result_EntryInfo_ptr_EntryInfo_ptr {
        __in_: __rewrap_range_EntryInfo_ptr_dc05(__first, result.__in_),
        __out_: __rewrap_iter_EntryInfo_ptr_1048(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4c8e(
    __first: *mut *mut LargePage,
    __last: *mut *mut LargePage,
    __out_first: *mut *mut LargePage,
) -> __in_out_result_f698 {
    let range = __unwrap_range_8481(__first, __last);
    let result: __in_out_result_f698 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_LargePage_ptr_LargePage_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_e98c(__out_first),
    );
    __in_out_result_f698 {
        __in_: __rewrap_range_2fab(__first, result.__in_),
        __out_: __rewrap_iter_2ba5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9538(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
    __out_first: *mut *mut LazyCompileDispatcher_Job,
) -> __in_out_result_Job_ptr_ptr_Job_ptr_ptr {
    let range = __unwrap_range_Job_ptr_ptr_Job_ptr_ptr(__first, __last);
    let result: __in_out_result_Job_ptr_ptr_Job_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Job_ptr_Job_ptr_0(range.first, range.second, __unwrap_iter_Job_ptr_ptr_a65d(__out_first));
    __in_out_result_Job_ptr_ptr_Job_ptr_ptr {
        __in_: __rewrap_range_Job_ptr_ptr_5552(__first, result.__in_),
        __out_: __rewrap_iter_Job_ptr_ptr_20ee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_46fc(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
    __out_first: *mut *mut LogEventListener,
) -> __in_out_result_29bb {
    let range = __unwrap_range_4d99(__first, __last);
    let result: __in_out_result_29bb = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_adbb(
        range.first,
        range.second,
        __unwrap_iter_4699(__out_first),
    );
    __in_out_result_29bb {
        __in_: __rewrap_range_a2c5(__first, result.__in_),
        __out_: __rewrap_iter_930f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2f9a(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    __out_first: *mut MemoryPool_PooledVirtualMemory,
) -> __in_out_result_7040 {
    let range = __unwrap_range_7324(__first, __last);
    let result: __in_out_result_7040 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9f2f(
        range.first,
        range.second,
        __unwrap_iter_457d(__out_first),
    );
    __in_out_result_7040 {
        __in_: __rewrap_range_fa79(__first, result.__in_),
        __out_: __rewrap_iter_2632(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6ea4(
    __first: *mut *mut MutablePage,
    __last: *mut *mut MutablePage,
    __out_first: *mut *mut MutablePage,
) -> __in_out_result_05c8 {
    let range = __unwrap_range_4c99(__first, __last);
    let result: __in_out_result_05c8 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_MutablePage_ptr_84a7(
        range.first,
        range.second,
        __unwrap_iter_39e3(__out_first),
    );
    __in_out_result_05c8 {
        __in_: __rewrap_range_6cf4(__first, result.__in_),
        __out_: __rewrap_iter_3e35(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3ae3(
    __first: *mut *mut NormalPage,
    __last: *mut *mut NormalPage,
    __out_first: *mut *mut NormalPage,
) -> __in_out_result_683b {
    let range = __unwrap_range_52d2(__first, __last);
    let result: __in_out_result_683b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_NormalPage_ptr_NormalPage_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_ca67(__out_first),
    );
    __in_out_result_683b {
        __in_: __rewrap_range_37d2(__first, result.__in_),
        __out_: __rewrap_iter_513c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1bc0(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    __out_first: *mut PooledPage,
) -> __in_out_result_PooledPage_ptr_PooledPage_ptr {
    let range = __unwrap_range_PooledPage_ptr_PooledPage_ptr(__first, __last);
    let result: __in_out_result_PooledPage_ptr_PooledPage_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_PooledPage_ptr_1026(range.first, range.second, __unwrap_iter_PooledPage_ptr_956f(__out_first));
    __in_out_result_PooledPage_ptr_PooledPage_ptr {
        __in_: __rewrap_range_PooledPage_ptr_8975(__first, result.__in_),
        __out_: __rewrap_iter_PooledPage_ptr_348b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f66f(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
    __out_first: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> __in_out_result_3a21 {
    let range = __unwrap_range_b166(__first, __last);
    let result: __in_out_result_3a21 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e9cf(
        range.first,
        range.second,
        __unwrap_iter_0234(__out_first),
    );
    __in_out_result_3a21 {
        __in_: __rewrap_range_6e35(__first, result.__in_),
        __out_: __rewrap_iter_7c9c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_dc29(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
    __out_first: *mut *mut *mut TurbofanCompilationJob,
) -> __in_out_result_982e {
    let range = __unwrap_range_127b(__first, __last);
    let result: __in_out_result_982e = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_d5f6(
        range.first,
        range.second,
        __unwrap_iter_f2e4(__out_first),
    );
    __in_out_result_982e {
        __in_: __rewrap_range_22f3(__first, result.__in_),
        __out_: __rewrap_iter_41a9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e411(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __out_first: __deque_iterator_31f5,
) -> __in_out_result_8c2d {
    let range = __unwrap_range_7494(__first, __last);
    let result: __in_out_result_8c2d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2182(
        range.first,
        range.second,
        __unwrap_iter_147e(__out_first),
    );
    __in_out_result_8c2d {
        __in_: __rewrap_range_ee5f(__first, result.__in_),
        __out_: __rewrap_iter_f603(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c007(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
    __out_first: *mut *mut TurbofanCompilationJob,
) -> __in_out_result_deec {
    let range = __unwrap_range_7494(__first, __last);
    let result: __in_out_result_deec = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2b4c(
        range.first,
        range.second,
        __unwrap_iter_125a(__out_first),
    );
    __in_out_result_deec {
        __in_: __rewrap_range_ee5f(__first, result.__in_),
        __out_: __rewrap_iter_9f7d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8923(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
    __out_first: *mut *mut Zone,
) -> __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr {
    let range = __unwrap_range_Zone_ptr_ptr_Zone_ptr_ptr(__first, __last);
    let result: __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Zone_ptr_Zone_ptr_0(range.first, range.second, __unwrap_iter_Zone_ptr_ptr_3fcb(__out_first));
    __in_out_result_Zone_ptr_ptr_Zone_ptr_ptr {
        __in_: __rewrap_range_Zone_ptr_ptr_be57(__first, result.__in_),
        __out_: __rewrap_iter_Zone_ptr_ptr_3871(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5eec(
    __first: *mut *mut *mut BasicBlock,
    __last: *mut *mut *mut BasicBlock,
    __out_first: *mut *mut *mut BasicBlock,
) -> __in_out_result_217f {
    let range = __unwrap_range_3d90(__first, __last);
    let result: __in_out_result_217f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8d9a(
        range.first,
        range.second,
        __unwrap_iter_c747(__out_first),
    );
    __in_out_result_217f {
        __in_: __rewrap_range_38a1(__first, result.__in_),
        __out_: __rewrap_iter_287b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bec3(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __out_first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> __in_out_result_3ef7 {
    let range = __unwrap_range_2c37(__first, __last);
    let result: __in_out_result_3ef7 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_3102(
        range.first,
        range.second,
        __unwrap_iter_f193(__out_first),
    );
    __in_out_result_3ef7 {
        __in_: __rewrap_range_9e22(__first, result.__in_),
        __out_: __rewrap_iter_7e21(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_42e0(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __out_first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> __in_out_result_f82d {
    let range = __unwrap_range_e6cc(__first, __last);
    let result: __in_out_result_f82d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ff11(
        range.first,
        range.second,
        __unwrap_iter_f776(__out_first),
    );
    __in_out_result_f82d {
        __in_: __rewrap_range_9a53(__first, result.__in_),
        __out_: __rewrap_iter_553e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ef7a(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __out_first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> __in_out_result_a75f {
    let range = __unwrap_range_af0a(__first, __last);
    let result: __in_out_result_a75f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_164e(
        range.first,
        range.second,
        __unwrap_iter_6aa8(__out_first),
    );
    __in_out_result_a75f {
        __in_: __rewrap_range_0b17(__first, result.__in_),
        __out_: __rewrap_iter_9632(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_60c0(
    __first: *mut CaseInfo,
    __last: *mut CaseInfo,
    __out_first: __wrap_iter_CaseInfo_ptr,
) -> __in_out_result_CaseInfo_ptr_2337 {
    let range = __unwrap_range_CaseInfo_ptr_CaseInfo_ptr(__first, __last);
    let result: __in_out_result_CaseInfo_ptr_CaseInfo_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_CaseInfo_CaseInfo_0(range.first, range.second, __unwrap_iter_800a(__out_first));
    __in_out_result_CaseInfo_ptr_2337 {
        __in_: __rewrap_range_CaseInfo_ptr_7834(__first, result.__in_),
        __out_: __rewrap_iter_909e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d269(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
    __out_first: *mut *mut ControlEquivalence_DFSStackEntry,
) -> __in_out_result_4ed0 {
    let range = __unwrap_range_2fff(__first, __last);
    let result: __in_out_result_4ed0 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_1623(
        range.first,
        range.second,
        __unwrap_iter_5720(__out_first),
    );
    __in_out_result_4ed0 {
        __in_: __rewrap_range_6852(__first, result.__in_),
        __out_: __rewrap_iter_b5bd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9d31(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
    __out_first: *mut *mut *mut DeoptimizationExit,
) -> __in_out_result_7934 {
    let range = __unwrap_range_ed15(__first, __last);
    let result: __in_out_result_7934 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_26c3(
        range.first,
        range.second,
        __unwrap_iter_a4e7(__out_first),
    );
    __in_out_result_7934 {
        __in_: __rewrap_range_6b02(__first, result.__in_),
        __out_: __rewrap_iter_5880(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5c4f(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
    __out_first: *mut *mut EffectGraphReducer_NodeState,
) -> __in_out_result_4c46 {
    let range = __unwrap_range_39c4(__first, __last);
    let result: __in_out_result_4c46 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_5e402(
            range.first,
            range.second,
            __unwrap_iter_b33a(__out_first),
        );
    __in_out_result_4c46 {
        __in_: __rewrap_range_8695(__first, result.__in_),
        __out_: __rewrap_iter_7bc7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c0b0(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
    __out_first: *mut *mut GraphReducer_NodeState,
) -> __in_out_result_ab66 {
    let range = __unwrap_range_02d8(__first, __last);
    let result: __in_out_result_ab66 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_e2d96(
            range.first,
            range.second,
            __unwrap_iter_cf9e(__out_first),
        );
    __in_out_result_ab66 {
        __in_: __rewrap_range_2ea4(__first, result.__in_),
        __out_: __rewrap_iter_6011(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_9993(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __out_first: *mut *mut Instruction,
) -> __in_out_result_eae9 {
    let range = __unwrap_range_89c8(__first, __last);
    let result: __in_out_result_eae9 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Instruction_ptr_0b33(
        range.first,
        range.second,
        __unwrap_iter_e3b7(__out_first),
    );
    __in_out_result_eae9 {
        __in_: __rewrap_range_848b(__first, result.__in_),
        __out_: __rewrap_iter_6a04(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_95c9(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __out_first: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> __in_out_result_6091 {
    let range = __unwrap_range_d65d(__first, __last);
    let result: __in_out_result_6091 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_cf3c(
        range.first,
        range.second,
        __unwrap_iter_a005(__out_first),
    );
    __in_out_result_6091 {
        __in_: __rewrap_range_87ea(__first, result.__in_),
        __out_: __rewrap_iter_c90d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0b7e(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
    __out_first: *mut *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_ptr_9dcd {
    let range = __unwrap_range_Node_ptr_ptr_ptr_0df0(__first, __last);
    let result: __in_out_result_Node_ptr_ptr_ptr_9dcd = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Node_ptr_ptr_Node_ptr_ptr_0(range.first, range.second, __unwrap_iter_Node_ptr_ptr_ptr_77ad(__out_first));
    __in_out_result_Node_ptr_ptr_ptr_9dcd {
        __in_: __rewrap_range_Node_ptr_ptr_ptr_4cfe(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_ptr_c13e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f6d9(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
    __out_first: *mut *mut RepresentationSelector_NodeState,
) -> __in_out_result_4353 {
    let range = __unwrap_range_a060(__first, __last);
    let result: __in_out_result_4353 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_NodeState_ptr_NodeState_ptr_0_NodeState_ptr_ptr_NodeState_ptr_ptr_NodeState_p_186b4(
            range.first,
            range.second,
            __unwrap_iter_873e(__out_first),
        );
    __in_out_result_4353 {
        __in_: __rewrap_range_1ad2(__first, result.__in_),
        __out_: __rewrap_iter_eb87(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_33fe(
    __first: *mut *mut RpoNumber,
    __last: *mut *mut RpoNumber,
    __out_first: *mut *mut RpoNumber,
) -> __in_out_result_3625 {
    let range = __unwrap_range_6f24(__first, __last);
    let result: __in_out_result_3625 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_RpoNumber_ptr_RpoNumber_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_e8c5(__out_first),
    );
    __in_out_result_3625 {
        __in_: __rewrap_range_07d9(__first, result.__in_),
        __out_: __rewrap_iter_efeb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ad47(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
    __out_first: *mut *mut OpIndex,
) -> __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    let range = __unwrap_range_OpIndex_ptr_ptr_OpIndex_ptr_ptr(__first, __last);
    let result: __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_OpIndex_ptr_OpIndex_ptr_0(range.first, range.second, __unwrap_iter_OpIndex_ptr_ptr_7e96(__out_first));
    __in_out_result_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
        __in_: __rewrap_range_OpIndex_ptr_ptr_5047(__first, result.__in_),
        __out_: __rewrap_iter_OpIndex_ptr_ptr_9b78(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8c3a(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
    __out_first: *mut *mut SnapshotTable_bool_SnapshotData,
) -> __in_out_result_2e9b {
    let range = __unwrap_range_3036(__first, __last);
    let result: __in_out_result_2e9b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_22be(
        range.first,
        range.second,
        __unwrap_iter_300e(__out_first),
    );
    __in_out_result_2e9b {
        __in_: __rewrap_range_f5ab(__first, result.__in_),
        __out_: __rewrap_iter_a179(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a91f(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __out_first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> __in_out_result_94b5 {
    let range = __unwrap_range_e427(__first, __last);
    let result: __in_out_result_94b5 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_d2a9(
        range.first,
        range.second,
        __unwrap_iter_4ec7(__out_first),
    );
    __in_out_result_94b5 {
        __in_: __rewrap_range_aad9(__first, result.__in_),
        __out_: __rewrap_iter_2286(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a53c(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __out_first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> __in_out_result_c155 {
    let range = __unwrap_range_1164(__first, __last);
    let result: __in_out_result_c155 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_148a(
        range.first,
        range.second,
        __unwrap_iter_7a72(__out_first),
    );
    __in_out_result_c155 {
        __in_: __rewrap_range_cc20(__first, result.__in_),
        __out_: __rewrap_iter_5f6d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5096(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __out_first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> __in_out_result_e962 {
    let range = __unwrap_range_adf8(__first, __last);
    let result: __in_out_result_e962 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_dacf(
        range.first,
        range.second,
        __unwrap_iter_34ba(__out_first),
    );
    __in_out_result_e962 {
        __in_: __rewrap_range_c23c(__first, result.__in_),
        __out_: __rewrap_iter_2f38(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_554e(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __out_first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> __in_out_result_68b3 {
    let range = __unwrap_range_6f54(__first, __last);
    let result: __in_out_result_68b3 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_b270(
        range.first,
        range.second,
        __unwrap_iter_83f9(__out_first),
    );
    __in_out_result_68b3 {
        __in_: __rewrap_range_221a(__first, result.__in_),
        __out_: __rewrap_iter_cda1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5654(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __out_first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> __in_out_result_f59a {
    let range = __unwrap_range_024a(__first, __last);
    let result: __in_out_result_f59a = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_8273(
        range.first,
        range.second,
        __unwrap_iter_850b(__out_first),
    );
    __in_out_result_f59a {
        __in_: __rewrap_range_48a4(__first, result.__in_),
        __out_: __rewrap_iter_33c2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5ae0(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __out_first: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> __in_out_result_0ea0 {
    let range = __unwrap_range_6136(__first, __last);
    let result: __in_out_result_0ea0 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_7bae(
        range.first,
        range.second,
        __unwrap_iter_c23c(__out_first),
    );
    __in_out_result_0ea0 {
        __in_: __rewrap_range_25d2(__first, result.__in_),
        __out_: __rewrap_iter_d2c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f399(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
    __out_first: *mut *mut SnapshotTable_Type_SnapshotData,
) -> __in_out_result_a235 {
    let range = __unwrap_range_2254(__first, __last);
    let result: __in_out_result_a235 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_4f6a(
        range.first,
        range.second,
        __unwrap_iter_0cd1(__out_first),
    );
    __in_out_result_a235 {
        __in_: __rewrap_range_d771(__first, result.__in_),
        __out_: __rewrap_iter_0b03(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_87c0(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __out_first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> __in_out_result_8d5c {
    let range = __unwrap_range_197b(__first, __last);
    let result: __in_out_result_8d5c = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_296e(
        range.first,
        range.second,
        __unwrap_iter_2631(__out_first),
    );
    __in_out_result_8d5c {
        __in_: __rewrap_range_2ac3(__first, result.__in_),
        __out_: __rewrap_iter_c38b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2ea6(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
    __out_first: *mut *mut FieldValuesTable_SnapshotData,
) -> __in_out_result_f5a7 {
    let range = __unwrap_range_a750(__first, __last);
    let result: __in_out_result_f5a7 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_66d9(
        range.first,
        range.second,
        __unwrap_iter_bcef(__out_first),
    );
    __in_out_result_f5a7 {
        __in_: __rewrap_range_f895(__first, result.__in_),
        __out_: __rewrap_iter_353b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3db0(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __out_first: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> __in_out_result_535d {
    let range = __unwrap_range_bfde(__first, __last);
    let result: __in_out_result_535d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SnapshotData_ptr_8b19(
        range.first,
        range.second,
        __unwrap_iter_76c6(__out_first),
    );
    __in_out_result_535d {
        __in_: __rewrap_range_3771(__first, result.__in_),
        __out_: __rewrap_iter_e951(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6c88(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> __in_out_result_b64d {
    let range = __unwrap_range_e272(__first, __last);
    let result: __in_out_result_b64d = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_5853(
        range.first,
        range.second,
        __unwrap_iter_45d7(__out_first),
    );
    __in_out_result_b64d {
        __in_: __rewrap_range_6949(__first, result.__in_),
        __out_: __rewrap_iter_dd83(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8a8e(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> __in_out_result_2efa {
    let range = __unwrap_range_4e28(__first, __last);
    let result: __in_out_result_2efa = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_572d(
        range.first,
        range.second,
        __unwrap_iter_9dac(__out_first),
    );
    __in_out_result_2efa {
        __in_: __rewrap_range_af18(__first, result.__in_),
        __out_: __rewrap_iter_1728(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8b81(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> __in_out_result_a4b9 {
    let range = __unwrap_range_f140(__first, __last);
    let result: __in_out_result_a4b9 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_cde5(
        range.first,
        range.second,
        __unwrap_iter_e1bf(__out_first),
    );
    __in_out_result_a4b9 {
        __in_: __rewrap_range_373a(__first, result.__in_),
        __out_: __rewrap_iter_556e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3d26(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __out_first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> __in_out_result_026b {
    let range = __unwrap_range_cb2c(__first, __last);
    let result: __in_out_result_026b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_cc3e(
        range.first,
        range.second,
        __unwrap_iter_a4a4(__out_first),
    );
    __in_out_result_026b {
        __in_: __rewrap_range_0c4d(__first, result.__in_),
        __out_: __rewrap_iter_c14b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_54f3(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __out_first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> __in_out_result_3ffb {
    let range = __unwrap_range_76eb(__first, __last);
    let result: __in_out_result_3ffb = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9635(
        range.first,
        range.second,
        __unwrap_iter_bc6a(__out_first),
    );
    __in_out_result_3ffb {
        __in_: __rewrap_range_181c(__first, result.__in_),
        __out_: __rewrap_iter_3513(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b6e7(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __out_first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> __in_out_result_2a09 {
    let range = __unwrap_range_fd52(__first, __last);
    let result: __in_out_result_2a09 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_2929(
        range.first,
        range.second,
        __unwrap_iter_c075(__out_first),
    );
    __in_out_result_2a09 {
        __in_: __rewrap_range_c6aa(__first, result.__in_),
        __out_: __rewrap_iter_180c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7cfc(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
    __out_first: *mut *mut SnapshotTableEntry_9c35,
) -> __in_out_result_a148 {
    let range = __unwrap_range_7167(__first, __last);
    let result: __in_out_result_a148 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_bb80(
        range.first,
        range.second,
        __unwrap_iter_d129(__out_first),
    );
    __in_out_result_a148 {
        __in_: __rewrap_range_53b8(__first, result.__in_),
        __out_: __rewrap_iter_368d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bb17(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> __in_out_result_e9af {
    let range = __unwrap_range_9a02(__first, __last);
    let result: __in_out_result_e9af = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_3f5e(
        range.first,
        range.second,
        __unwrap_iter_613b(__out_first),
    );
    __in_out_result_e9af {
        __in_: __rewrap_range_9973(__first, result.__in_),
        __out_: __rewrap_iter_be94(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b8c4(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> __in_out_result_6eed {
    let range = __unwrap_range_a26f(__first, __last);
    let result: __in_out_result_6eed = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_252e(
        range.first,
        range.second,
        __unwrap_iter_2525(__out_first),
    );
    __in_out_result_6eed {
        __in_: __rewrap_range_26df(__first, result.__in_),
        __out_: __rewrap_iter_b711(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b6c7(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __out_first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> __in_out_result_7d22 {
    let range = __unwrap_range_9bd6(__first, __last);
    let result: __in_out_result_7d22 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_881b(
        range.first,
        range.second,
        __unwrap_iter_3abf(__out_first),
    );
    __in_out_result_7d22 {
        __in_: __rewrap_range_2e0e(__first, result.__in_),
        __out_: __rewrap_iter_6fa4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_393d(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __out_first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> __in_out_result_9723 {
    let range = __unwrap_range_a62d(__first, __last);
    let result: __in_out_result_9723 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_5d76(
        range.first,
        range.second,
        __unwrap_iter_e815(__out_first),
    );
    __in_out_result_9723 {
        __in_: __rewrap_range_2a01(__first, result.__in_),
        __out_: __rewrap_iter_065f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ee65(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __out_first: *mut SwitchOp_Case,
) -> __in_out_result_Case_ptr_Case_ptr {
    let range = __unwrap_range_Case_ptr_Case_ptr(__first, __last);
    let result: __in_out_result_Case_ptr_Case_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Case_Case_0(
        range.first,
        range.second,
        __unwrap_iter_Case_ptr_7676(__out_first),
    );
    __in_out_result_Case_ptr_Case_ptr {
        __in_: __rewrap_range_Case_ptr_Case_ptr_Case_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Case_ptr_68b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2a38(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __out_first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> __in_out_result_215e {
    let range = __unwrap_range_5c48(__first, __last);
    let result: __in_out_result_215e = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_20ce(
        range.first,
        range.second,
        __unwrap_iter_d490(__out_first),
    );
    __in_out_result_215e {
        __in_: __rewrap_range_0280(__first, result.__in_),
        __out_: __rewrap_iter_af99(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b54c(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
    __out_first: *mut *mut *mut LoopEffects,
) -> __in_out_result_2319 {
    let range = __unwrap_range_3b56(__first, __last);
    let result: __in_out_result_2319 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e6ae(
        range.first,
        range.second,
        __unwrap_iter_efc1(__out_first),
    );
    __in_out_result_2319 {
        __in_: __rewrap_range_437f(__first, result.__in_),
        __out_: __rewrap_iter_2b9f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_eb36(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __out_first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> __in_out_result_d65c {
    let range = __unwrap_range_e57f(__first, __last);
    let result: __in_out_result_d65c = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b30d(
        range.first,
        range.second,
        __unwrap_iter_e2f9(__out_first),
    );
    __in_out_result_d65c {
        __in_: __rewrap_range_e38f(__first, result.__in_),
        __out_: __rewrap_iter_d6b2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_de26(
    __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __out_first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> __in_out_result_4fa3 {
    let range = __unwrap_range_0a37(__first, __last);
    let result: __in_out_result_4fa3 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SpillSlotInfo_SpillSlotInfo_0(
        range.first,
        range.second,
        __unwrap_iter_1ede(__out_first),
    );
    __in_out_result_4fa3 {
        __in_: __rewrap_range_0ed4(__first, result.__in_),
        __out_: __rewrap_iter_9431(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_140b(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
    __out_first: *mut *mut Tree,
) -> __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
    let range = __unwrap_range_Tree_ptr_ptr_Tree_ptr_ptr(__first, __last);
    let result: __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Tree_ptr_Tree_ptr_0(range.first, range.second, __unwrap_iter_Tree_ptr_ptr_9357(__out_first));
    __in_out_result_Tree_ptr_ptr_Tree_ptr_ptr {
        __in_: __rewrap_range_Tree_ptr_ptr_99f3(__first, result.__in_),
        __out_: __rewrap_iter_Tree_ptr_ptr_d128(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_09c4(
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    __out_first: *mut WeakScriptHandle,
) -> __in_out_result_ca00 {
    let range = __unwrap_range_03e6(__first, __last);
    let result: __in_out_result_ca00 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_75b2(
        range.first,
        range.second,
        __unwrap_iter_9b92(__out_first),
    );
    __in_out_result_ca00 {
        __in_: __rewrap_range_f661(__first, result.__in_),
        __out_: __rewrap_iter_84ea(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bee1(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    __out_first: *mut DebugInfoImpl_CachedDebuggingCode,
) -> __in_out_result_d763 {
    let range = __unwrap_range_e4f5(__first, __last);
    let result: __in_out_result_d763 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_97a6(
        range.first,
        range.second,
        __unwrap_iter_7d40(__out_first),
    );
    __in_out_result_d763 {
        __in_: __rewrap_range_701a(__first, result.__in_),
        __out_: __rewrap_iter_0275(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cdae(
    __first: *mut DebugSideTable_Entry_Value,
    __last: *mut DebugSideTable_Entry_Value,
    __out_first: *mut DebugSideTable_Entry_Value,
) -> __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 {
    let range = __unwrap_range_Value_ptr_Value_ptr(__first, __last);
    let result: __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Value_Value_0(range.first, range.second, __unwrap_iter_Value_ptr_a5dc(__out_first));
    __Cr___in_out_result_Value_ptr_Value_ptr_1dce8 {
        __in_: __rewrap_range_Value_ptr_Value_ptr_Value_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Value_ptr_1acc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c8bf(
    __first: *mut WasmCompilationUnit,
    __last: *mut WasmCompilationUnit,
    __out_first: *mut WasmCompilationUnit,
) -> __in_out_result_4fb4 {
    let range = __unwrap_range_89bd(__first, __last);
    let result: __in_out_result_4fb4 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_6797(
        range.first,
        range.second,
        __unwrap_iter_8bec(__out_first),
    );
    __in_out_result_4fb4 {
        __in_: __rewrap_range_5fee(__first, result.__in_),
        __out_: __rewrap_iter_53ee(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3d57(
    __first: *mut WasmExport,
    __last: *mut WasmExport,
    __out_first: __wrap_iter_WasmExport_ptr,
) -> __in_out_result_WasmExport_ptr_33b2 {
    let range = __unwrap_range_WasmExport_ptr_WasmExport_ptr(__first, __last);
    let result: __in_out_result_WasmExport_ptr_WasmExport_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_WasmExport_WasmExport_0(range.first, range.second, __unwrap_iter_739e(__out_first));
    __in_out_result_WasmExport_ptr_33b2 {
        __in_: __rewrap_range_WasmExport_ptr_3fae(__first, result.__in_),
        __out_: __rewrap_iter_efb3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4201(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
    __out_first: *mut *mut Sampler,
) -> __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr {
    let range = __unwrap_range_Sampler_ptr_ptr_Sampler_ptr_ptr(__first, __last);
    let result: __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Sampler_ptr_Sampler_ptr_0(range.first, range.second, __unwrap_iter_Sampler_ptr_ptr_ff1a(__out_first));
    __in_out_result_Sampler_ptr_ptr_Sampler_ptr_ptr {
        __in_: __rewrap_range_Sampler_ptr_ptr_bd2e(__first, result.__in_),
        __out_: __rewrap_iter_Sampler_ptr_ptr_cc28(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cbed(
    __first: *mut *mut State,
    __last: *mut *mut State,
    __out_first: *mut *mut State,
) -> __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
    let range = __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_0fcc7(__first, __last);
    let result: __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_State_ptr_State_ptr_0_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_const_3a989(
            range.first,
            range.second,
            __unwrap_iter_State_ptr_ptr_7886(__out_first),
        );
    __Cr___in_out_result_State_ptr_ptr_State_ptr_ptr_afd8b {
        __in_: __rewrap_range_State_ptr_ptr_70a9(__first, result.__in_),
        __out_: __rewrap_iter_State_ptr_ptr_01ca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_d7c8(
    __first: *mut String16,
    __last: *mut String16,
    __out_first: *mut String16,
) -> __in_out_result_String16_ptr_String16_ptr {
    let range = __unwrap_range_String16_ptr_String16_ptr(__first, __last);
    let result: __in_out_result_String16_ptr_String16_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_String16_ptr_0054(range.first, range.second, __unwrap_iter_String16_ptr_dce5(__out_first));
    __in_out_result_String16_ptr_String16_ptr {
        __in_: __rewrap_range_String16_ptr_19fd(__first, result.__in_),
        __out_: __rewrap_iter_String16_ptr_9081(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8147(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __out_first: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> __in_out_result_391a {
    let range = __unwrap_range_2c65(__first, __last);
    let result: __in_out_result_391a = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_CachedScript_ptr_9881(
        range.first,
        range.second,
        __unwrap_iter_749a(__out_first),
    );
    __in_out_result_391a {
        __in_: __rewrap_range_a790(__first, result.__in_),
        __out_: __rewrap_iter_7bc2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b580(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __out_first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> __in_out_result_d17a {
    let range = __unwrap_range_f7b9(__first, __last);
    let result: __in_out_result_d17a = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0e12(
        range.first,
        range.second,
        __unwrap_iter_6e44(__out_first),
    );
    __in_out_result_d17a {
        __in_: __rewrap_range_d00c(__first, result.__in_),
        __out_: __rewrap_iter_c0e9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c19e(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __out_first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> __in_out_result_fb10 {
    let range = __unwrap_range_9af9(__first, __last);
    let result: __in_out_result_fb10 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_5aa5(
        range.first,
        range.second,
        __unwrap_iter_1e97(__out_first),
    );
    __in_out_result_fb10 {
        __in_: __rewrap_range_4004(__first, result.__in_),
        __out_: __rewrap_iter_88f5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_424b(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
    __out_first: *mut Option<unsafe fn(*mut Isolate)>,
) -> __in_out_result_fn_ptr_fn_ptr {
    let range = __unwrap_range_fn_ptr_fn_ptr(__first, __last);
    let result: __in_out_result_fn_ptr_fn_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_fn_fn_0(
        range.first,
        range.second,
        __unwrap_iter_fn_ptr_7af0(__out_first),
    );
    __in_out_result_fn_ptr_fn_ptr {
        __in_: __rewrap_range_fn_ptr_fn_ptr_fn_ptr(__first, result.__in_),
        __out_: __rewrap_iter_fn_ptr_fn_ptr_252e(__out_first, result.__out_),
    }
}

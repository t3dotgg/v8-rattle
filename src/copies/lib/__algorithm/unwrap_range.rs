//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{LocalUnchecked_Message, LocalUnchecked_Module};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::unwrap_iter::{__rewrap_iter_usize_ptr_52c7, __unwrap_iter_usize_ptr_4586};
use crate::lib::__bit_reference::__bit_iterator___bitset_2_128_0;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr, __wrap_iter_i8_ptr, __wrap_iter_string_ptr,
};
use crate::lib::__memory::shared_ptr::{shared_ptr_Global_Value, shared_ptr_StackFrame};
use crate::lib::__utility::pair::{
    pair_0ef7, pair_const_i8_ptr_const_i8_ptr, pair_const_string_ptr_be35, pair_i32_i32, pair_string_ptr_string_ptr,
    pair_string_string, pair_usize_usize,
};
use crate::lib::regex::{__state_i8, csub_match};
use crate::lib::string::string;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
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
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_023e, __rewrap_iter_0275, __rewrap_iter_03cb, __rewrap_iter_065f, __rewrap_iter_0b03,
    __rewrap_iter_0f82, __rewrap_iter_1365, __rewrap_iter_15cd, __rewrap_iter_1728, __rewrap_iter_180c,
    __rewrap_iter_1b6a, __rewrap_iter_1c6c, __rewrap_iter_1cc6, __rewrap_iter_1d28, __rewrap_iter_2108,
    __rewrap_iter_2286, __rewrap_iter_2481, __rewrap_iter_24f8, __rewrap_iter_2632, __rewrap_iter_275f,
    __rewrap_iter_287b, __rewrap_iter_296f, __rewrap_iter_2b69, __rewrap_iter_2b9f, __rewrap_iter_2ba5,
    __rewrap_iter_2e39, __rewrap_iter_2f0e, __rewrap_iter_2f38, __rewrap_iter_31b1, __rewrap_iter_31ce,
    __rewrap_iter_33c2, __rewrap_iter_34a7, __rewrap_iter_3513, __rewrap_iter_353b, __rewrap_iter_3561,
    __rewrap_iter_357a, __rewrap_iter_361e, __rewrap_iter_368d, __rewrap_iter_3981, __rewrap_iter_3a27,
    __rewrap_iter_3bee, __rewrap_iter_3bf9, __rewrap_iter_3d29, __rewrap_iter_3e35, __rewrap_iter_3e94,
    __rewrap_iter_3eed, __rewrap_iter_4088, __rewrap_iter_411c, __rewrap_iter_41a9, __rewrap_iter_41c0,
    __rewrap_iter_4211, __rewrap_iter_4443, __rewrap_iter_4537, __rewrap_iter_4865, __rewrap_iter_49b1,
    __rewrap_iter_4c5d, __rewrap_iter_5028, __rewrap_iter_513c, __rewrap_iter_51fc, __rewrap_iter_524d,
    __rewrap_iter_53ee, __rewrap_iter_553e, __rewrap_iter_556e, __rewrap_iter_585f, __rewrap_iter_5880,
    __rewrap_iter_5907, __rewrap_iter_5a8f, __rewrap_iter_5f6d, __rewrap_iter_6011, __rewrap_iter_617a,
    __rewrap_iter_63df, __rewrap_iter_651b, __rewrap_iter_659f, __rewrap_iter_666b, __rewrap_iter_6a04,
    __rewrap_iter_6b1f, __rewrap_iter_6c09, __rewrap_iter_6dfd, __rewrap_iter_6f99, __rewrap_iter_6fa4,
    __rewrap_iter_725c, __rewrap_iter_7261, __rewrap_iter_747b, __rewrap_iter_7519, __rewrap_iter_7828,
    __rewrap_iter_7b7f, __rewrap_iter_7bc2, __rewrap_iter_7bc7, __rewrap_iter_7c9c, __rewrap_iter_7cb4,
    __rewrap_iter_7dd9, __rewrap_iter_7e21, __rewrap_iter_84ea, __rewrap_iter_8743, __rewrap_iter_8888,
    __rewrap_iter_88f5, __rewrap_iter_8c05, __rewrap_iter_8c35, __rewrap_iter_8cf0, __rewrap_iter_909e,
    __rewrap_iter_91ec, __rewrap_iter_930f, __rewrap_iter_9337, __rewrap_iter_9431, __rewrap_iter_948e,
    __rewrap_iter_94c3, __rewrap_iter_9632, __rewrap_iter_97b9, __rewrap_iter_981f, __rewrap_iter_99dd,
    __rewrap_iter_9b13, __rewrap_iter_9c23, __rewrap_iter_9dd5, __rewrap_iter_9f54, __rewrap_iter_9f7d,
    __rewrap_iter_BasePage_ptr_ptr_ff60, __rewrap_iter_Block_ptr_ptr_1968, __rewrap_iter_Block_ptr_ptr_28c8,
    __rewrap_iter_CallTarget_ptr_ea7b, __rewrap_iter_CaseInfo_ptr_dc80, __rewrap_iter_Case_ptr_68b1,
    __rewrap_iter_Cluster_ptr_ptr_5ab2, __rewrap_iter_EntryInfo_ptr_1048, __rewrap_iter_Flag_ptr_dea8,
    __rewrap_iter_FrameSummary_ptr_568d, __rewrap_iter_HeapBase_ptr_ptr_6f74, __rewrap_iter_Interval_ptr_6c2e,
    __rewrap_iter_Job_ptr_ptr_20ee, __rewrap_iter_MemoryRange_ptr_12e0, __rewrap_iter_Node_ptr_ptr_8471,
    __rewrap_iter_Node_ptr_ptr_c16f, __rewrap_iter_Node_ptr_ptr_d37e, __rewrap_iter_Node_ptr_ptr_ptr_c13e,
    __rewrap_iter_OpIndex_ptr_e674, __rewrap_iter_OpIndex_ptr_ptr_9b78, __rewrap_iter_PooledPage_ptr_348b,
    __rewrap_iter_PreFinalizer_ptr_3ee6, __rewrap_iter_Sampler_ptr_ptr_cc28, __rewrap_iter_State_ptr_ptr_01ca,
    __rewrap_iter_State_ptr_ptr_9c8e, __rewrap_iter_String16_ptr_9081, __rewrap_iter_Tree_ptr_ptr_d128,
    __rewrap_iter_UseInterval_ptr_a10d, __rewrap_iter_V_Object_ptr_63d8, __rewrap_iter_ValueType_ptr_fa87,
    __rewrap_iter_Value_ptr_1acc, __rewrap_iter_WasmCode_ptr_ptr_4c24, __rewrap_iter_WasmExport_ptr_fc23,
    __rewrap_iter_Zone_ptr_ptr_3871, __rewrap_iter_a179, __rewrap_iter_a303, __rewrap_iter_a43f, __rewrap_iter_a5a7,
    __rewrap_iter_aeb6, __rewrap_iter_af7d, __rewrap_iter_af99, __rewrap_iter_b0f7, __rewrap_iter_b14e,
    __rewrap_iter_b5bd, __rewrap_iter_b6fe, __rewrap_iter_b711, __rewrap_iter_b815, __rewrap_iter_bc31,
    __rewrap_iter_bd01, __rewrap_iter_be94, __rewrap_iter_bf80, __rewrap_iter_c0e9, __rewrap_iter_c14b,
    __rewrap_iter_c38b, __rewrap_iter_c5ec, __rewrap_iter_c62b, __rewrap_iter_c90d, __rewrap_iter_cda1,
    __rewrap_iter_cdfd, __rewrap_iter_cf5e, __rewrap_iter_const_Sample_ptr_1dbf, __rewrap_iter_const_Type_ptr_afb5,
    __rewrap_iter_const_f32_ptr_1a61, __rewrap_iter_const_f64_ptr_8d56, __rewrap_iter_const_fn_ptr_3a3d,
    __rewrap_iter_const_i32_ptr_cfad, __rewrap_iter_const_i8_ptr_ptr_d9b2, __rewrap_iter_const_string_ptr_edd8,
    __rewrap_iter_const_u16_ptr_2679, __rewrap_iter_const_u16_ptr_c3d0, __rewrap_iter_const_u32_ptr_e1e3,
    __rewrap_iter_const_u8_ptr_6cd8, __rewrap_iter_const_usize_ptr_d9dc, __rewrap_iter_d11b, __rewrap_iter_d1c4,
    __rewrap_iter_d2c3, __rewrap_iter_d371, __rewrap_iter_d445, __rewrap_iter_d6b2, __rewrap_iter_db20,
    __rewrap_iter_db7b, __rewrap_iter_dd83, __rewrap_iter_e2ae, __rewrap_iter_e30a, __rewrap_iter_e5bd,
    __rewrap_iter_e653, __rewrap_iter_e6d2, __rewrap_iter_e81c, __rewrap_iter_e951, __rewrap_iter_eb87,
    __rewrap_iter_ed81, __rewrap_iter_ed9c, __rewrap_iter_efac, __rewrap_iter_efb3, __rewrap_iter_efeb,
    __rewrap_iter_f0f9, __rewrap_iter_f127, __rewrap_iter_f32_ptr_f32_ptr_a995, __rewrap_iter_f3c3, __rewrap_iter_f603,
    __rewrap_iter_f64_ptr_f64_ptr_3aa2, __rewrap_iter_f80b, __rewrap_iter_f94b, __rewrap_iter_fa5d, __rewrap_iter_fb27,
    __rewrap_iter_fd42, __rewrap_iter_fn_ptr_fn_ptr_252e, __rewrap_iter_i32_ptr_i32_ptr_1eb3,
    __rewrap_iter_i32_ptr_ptr_27c3, __rewrap_iter_string_ptr_6f15, __rewrap_iter_u16_ptr_u16_ptr_6fdb,
    __rewrap_iter_u32_ptr_u32_ptr_7e41, __rewrap_iter_u8_ptr_u8_ptr_62e3, __rewrap_iter_usize_ptr_ptr_fdbd,
    __unwrap_iter_0234, __unwrap_iter_0376, __unwrap_iter_05b5, __unwrap_iter_0774, __unwrap_iter_0915,
    __unwrap_iter_0b0e, __unwrap_iter_0c4d, __unwrap_iter_0cd1, __unwrap_iter_0d20, __unwrap_iter_0f73,
    __unwrap_iter_0fde, __unwrap_iter_110d, __unwrap_iter_125a, __unwrap_iter_146d, __unwrap_iter_147e,
    __unwrap_iter_148f, __unwrap_iter_1762, __unwrap_iter_1bc1, __unwrap_iter_1e97, __unwrap_iter_1ea7,
    __unwrap_iter_1ede, __unwrap_iter_2525, __unwrap_iter_2631, __unwrap_iter_2770, __unwrap_iter_27ee,
    __unwrap_iter_29db, __unwrap_iter_2a84, __unwrap_iter_2be0, __unwrap_iter_300e, __unwrap_iter_32b2,
    __unwrap_iter_34ba, __unwrap_iter_366b, __unwrap_iter_385b, __unwrap_iter_38fc, __unwrap_iter_39a7,
    __unwrap_iter_39e3, __unwrap_iter_3abf, __unwrap_iter_41dc, __unwrap_iter_42c4, __unwrap_iter_43e6,
    __unwrap_iter_4500, __unwrap_iter_4542, __unwrap_iter_4575, __unwrap_iter_457d, __unwrap_iter_45d7,
    __unwrap_iter_4699, __unwrap_iter_47df, __unwrap_iter_48c9, __unwrap_iter_4941, __unwrap_iter_4975,
    __unwrap_iter_4acb, __unwrap_iter_4bb7, __unwrap_iter_4c14, __unwrap_iter_4cb0, __unwrap_iter_4ce6,
    __unwrap_iter_4d97, __unwrap_iter_4e20, __unwrap_iter_4e36, __unwrap_iter_4ec2, __unwrap_iter_4ec7,
    __unwrap_iter_4fe8, __unwrap_iter_5132, __unwrap_iter_54f7, __unwrap_iter_5720, __unwrap_iter_59a7,
    __unwrap_iter_5a9d, __unwrap_iter_5b39, __unwrap_iter_5c45, __unwrap_iter_5e56, __unwrap_iter_5fb6,
    __unwrap_iter_6075, __unwrap_iter_613b, __unwrap_iter_6166, __unwrap_iter_637e, __unwrap_iter_6618,
    __unwrap_iter_6a0c, __unwrap_iter_6a9c, __unwrap_iter_6aa8, __unwrap_iter_6b33, __unwrap_iter_6c3f,
    __unwrap_iter_6e44, __unwrap_iter_6f95, __unwrap_iter_70d9, __unwrap_iter_7141, __unwrap_iter_739e,
    __unwrap_iter_749a, __unwrap_iter_750e, __unwrap_iter_75ac, __unwrap_iter_75b2, __unwrap_iter_76c6,
    __unwrap_iter_76ec, __unwrap_iter_7827, __unwrap_iter_7939, __unwrap_iter_7a72, __unwrap_iter_7ba2,
    __unwrap_iter_7c5c, __unwrap_iter_7cff, __unwrap_iter_7d40, __unwrap_iter_7eb3, __unwrap_iter_800a,
    __unwrap_iter_8229, __unwrap_iter_82b6, __unwrap_iter_8303, __unwrap_iter_8306, __unwrap_iter_8349,
    __unwrap_iter_83f9, __unwrap_iter_843f, __unwrap_iter_84bc, __unwrap_iter_850b, __unwrap_iter_85a9,
    __unwrap_iter_86de, __unwrap_iter_873e, __unwrap_iter_8858, __unwrap_iter_8add, __unwrap_iter_8bec,
    __unwrap_iter_8e94, __unwrap_iter_8fad, __unwrap_iter_91ff, __unwrap_iter_927a, __unwrap_iter_947a,
    __unwrap_iter_9641, __unwrap_iter_9796, __unwrap_iter_9b92, __unwrap_iter_9dac,
    __unwrap_iter_BasePage_ptr_ptr_bf0f, __unwrap_iter_Block_ptr_ptr_dfdc, __unwrap_iter_Block_ptr_ptr_e8aa,
    __unwrap_iter_CallTarget_ptr_911a, __unwrap_iter_CaseInfo_ptr_b7ad, __unwrap_iter_Case_ptr_7676,
    __unwrap_iter_Cluster_ptr_ptr_0ac9, __unwrap_iter_EntryInfo_ptr_4ca0, __unwrap_iter_Flag_ptr_a122,
    __unwrap_iter_FrameSummary_ptr_658b, __unwrap_iter_HeapBase_ptr_ptr_6fe0, __unwrap_iter_Interval_ptr_c99d,
    __unwrap_iter_Job_ptr_ptr_a65d, __unwrap_iter_MemoryRange_ptr_d051, __unwrap_iter_Node_ptr_ptr_785f,
    __unwrap_iter_Node_ptr_ptr_d11b, __unwrap_iter_Node_ptr_ptr_eb0f, __unwrap_iter_Node_ptr_ptr_ptr_77ad,
    __unwrap_iter_OpIndex_ptr_1faf, __unwrap_iter_OpIndex_ptr_ptr_7e96, __unwrap_iter_PooledPage_ptr_956f,
    __unwrap_iter_PreFinalizer_ptr_ffa8, __unwrap_iter_Sampler_ptr_ptr_ff1a, __unwrap_iter_State_ptr_ptr_2f75,
    __unwrap_iter_State_ptr_ptr_7886, __unwrap_iter_String16_ptr_dce5, __unwrap_iter_Tree_ptr_ptr_9357,
    __unwrap_iter_UseInterval_ptr_d58f, __unwrap_iter_V_Object_ptr_0459, __unwrap_iter_ValueType_ptr_e31a,
    __unwrap_iter_Value_ptr_a5dc, __unwrap_iter_WasmCode_ptr_ptr_5870, __unwrap_iter_WasmExport_ptr_a633,
    __unwrap_iter_Zone_ptr_ptr_3fcb, __unwrap_iter_a005, __unwrap_iter_a0f4, __unwrap_iter_a4a4, __unwrap_iter_a4e7,
    __unwrap_iter_a5ad, __unwrap_iter_a850, __unwrap_iter_a9e0, __unwrap_iter_aae9, __unwrap_iter_ac75,
    __unwrap_iter_ad1d, __unwrap_iter_af6d, __unwrap_iter_b1ca, __unwrap_iter_b33a, __unwrap_iter_b3ed,
    __unwrap_iter_b5a9, __unwrap_iter_b65f, __unwrap_iter_b8c2, __unwrap_iter_b8ed, __unwrap_iter_ba97,
    __unwrap_iter_bb07, __unwrap_iter_bc6a, __unwrap_iter_bcc3, __unwrap_iter_bcef, __unwrap_iter_bd70,
    __unwrap_iter_bfab, __unwrap_iter_c075, __unwrap_iter_c23c, __unwrap_iter_c47e, __unwrap_iter_c498,
    __unwrap_iter_c4ad, __unwrap_iter_c747, __unwrap_iter_c79b, __unwrap_iter_c7f5, __unwrap_iter_ca67,
    __unwrap_iter_cb76, __unwrap_iter_cf6c, __unwrap_iter_cf9e, __unwrap_iter_const_Sample_ptr_3d72,
    __unwrap_iter_const_Type_ptr_a605, __unwrap_iter_const_f32_ptr_b7ac, __unwrap_iter_const_f64_ptr_4b29,
    __unwrap_iter_const_fn_ptr_e596, __unwrap_iter_const_i32_ptr_d508, __unwrap_iter_const_i8_ptr_ptr_ac87,
    __unwrap_iter_const_string_ptr_981d, __unwrap_iter_const_u16_ptr_46ed, __unwrap_iter_const_u16_ptr_97a7,
    __unwrap_iter_const_u32_ptr_415b, __unwrap_iter_const_u8_ptr_e654, __unwrap_iter_const_usize_ptr_c343,
    __unwrap_iter_d0e3, __unwrap_iter_d129, __unwrap_iter_d1f3, __unwrap_iter_d2c3, __unwrap_iter_d490,
    __unwrap_iter_d4d9, __unwrap_iter_da30, __unwrap_iter_dee6, __unwrap_iter_dfd5, __unwrap_iter_e1bf,
    __unwrap_iter_e2f9, __unwrap_iter_e3b7, __unwrap_iter_e659, __unwrap_iter_e763, __unwrap_iter_e7d7,
    __unwrap_iter_e815, __unwrap_iter_e8c5, __unwrap_iter_e98c, __unwrap_iter_ea61, __unwrap_iter_eac3,
    __unwrap_iter_ebf1, __unwrap_iter_ed7a, __unwrap_iter_eeaa, __unwrap_iter_eec3, __unwrap_iter_efc1,
    __unwrap_iter_efe4, __unwrap_iter_f193, __unwrap_iter_f2b9, __unwrap_iter_f2e4, __unwrap_iter_f32_ptr_c86e,
    __unwrap_iter_f3ea, __unwrap_iter_f5a4, __unwrap_iter_f64_ptr_78d3, __unwrap_iter_f776, __unwrap_iter_f9a7,
    __unwrap_iter_f9cb, __unwrap_iter_ff7d, __unwrap_iter_ff9b, __unwrap_iter_fn_ptr_7af0, __unwrap_iter_i32_ptr_75bc,
    __unwrap_iter_i32_ptr_ptr_7e1d, __unwrap_iter_i8_ptr_c87f, __unwrap_iter_string_ptr_a0a5,
    __unwrap_iter_u16_ptr_cd74, __unwrap_iter_u32_ptr_9efb, __unwrap_iter_u8_ptr_6b9a,
    __unwrap_iter_usize_ptr_ptr_112e,
};
use crate::src::copies::lib::__hash_table::__hash_const_iterator_fc21;
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_1bb5, reverse_iterator_CaseInfo_ptr, reverse_iterator_Case_ptr, reverse_iterator_Tree_ptr_ptr,
    reverse_iterator_WasmExport_ptr, reverse_iterator_ca97, reverse_iterator_pair_i32_Node_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_545b, __wrap_iter_6549, __wrap_iter_769d,
    __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr, __wrap_iter_CaseInfo_ptr, __wrap_iter_MemoryRange_ptr,
    __wrap_iter_Tagged_HeapObject_ptr, __wrap_iter_WasmCompilationUnit_ptr, __wrap_iter_WasmExport_ptr,
    __wrap_iter_const_string_view_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile,
    unique_ptr_DelayedEventBase, unique_ptr_HeapSnapshot, unique_ptr_IdleTask, unique_ptr_Inspectable,
    unique_ptr_TurbofanCompilationJob, unique_ptr_V8ConsoleMessage, unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_i32_50d3;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_0a1b_f0a1b, __Cr_pair_Block_ptr_ptr_Block_ptr_ptr_13cd0, __Cr_pair_Block_ptr_ptr_Block_ptr_ptr_5bd96,
    __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_1458c, __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_b3f8b,
    __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_fb9f6, __Cr_pair_State_ptr_ptr_State_ptr_ptr_ada6c,
    __Cr_pair_State_ptr_ptr_State_ptr_ptr_cfd0e, __Cr_pair_const_u16_ptr_const_u16_ptr_949bb,
    __Cr_pair_const_u16_ptr_const_u16_ptr_df0da, __Cr_pair_fn_void_ptr_0232b, __Cr_pair_fn_void_ptr_77475,
    __Cr_pair_fn_void_ptr_b2c61, __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949,
    __Cr_pair_span_const_u8_member_1bc98, __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f,
    __Cr_pair_span_const_u8_member_f376f, pair_043c, pair_0441, pair_0473, pair_051a, pair_0746, pair_085e, pair_08ee,
    pair_098f, pair_0b65, pair_0ca2, pair_1029, pair_1031, pair_1477, pair_147c, pair_15d0, pair_1707, pair_174c,
    pair_1854, pair_1a2e, pair_1d27, pair_1f5d, pair_2232, pair_231b, pair_23df, pair_248b, pair_2542, pair_25ff,
    pair_2805, pair_2a27, pair_2b32, pair_2db6, pair_2f5a, pair_31e5, pair_31f5, pair_326f, pair_33b6, pair_34f2,
    pair_3567, pair_36a9, pair_36ae, pair_374c, pair_39df, pair_3a50, pair_3d8e, pair_3db7, pair_3e5f, pair_3eb8,
    pair_3f81, pair_3faa, pair_3fff, pair_4284, pair_434f, pair_4478, pair_4817, pair_48cc, pair_4c3d, pair_4d46,
    pair_4e30, pair_5191, pair_560e, pair_5612, pair_574f, pair_59fb, pair_5c0a, pair_5c1a, pair_5c78, pair_5f16,
    pair_5f2f, pair_5f63, pair_60c0, pair_613f, pair_62fe, pair_64b9, pair_65ce, pair_6605, pair_66f8, pair_6868,
    pair_6ee3, pair_714a, pair_733d, pair_73eb, pair_74c6, pair_7c88, pair_7cac, pair_7cbd, pair_7f69, pair_7f80,
    pair_80a1, pair_8229, pair_826e, pair_8462, pair_84be, pair_8525, pair_8553, pair_8727, pair_896c, pair_8b01,
    pair_8d0d, pair_8ea5, pair_8f0e, pair_9009, pair_90b0, pair_9158, pair_91fe, pair_923c, pair_97fe, pair_9ca4,
    pair_9fd5, pair_BasePage_ptr_ptr_2861, pair_CallTarget_ptr_CallTarget_ptr, pair_CaseInfo_ptr_CaseInfo_ptr,
    pair_Case_ptr_Case_ptr, pair_Cluster_ptr_ptr_Cluster_ptr_ptr, pair_EntryInfo_ptr_EntryInfo_ptr,
    pair_Flag_ptr_Flag_ptr, pair_FrameSummary_ptr_c1f8, pair_Handle_String__Handle_Object, pair_HeapBase_ptr_ptr_a1d3,
    pair_InstanceType_MapRef, pair_Interval_ptr_Interval_ptr, pair_Job_ptr_ptr_Job_ptr_ptr,
    pair_MemoryRange_ptr_MemoryRange_ptr, pair_Nestability_unique_ptr_Task, pair_Node_ptr_ptr_ptr_865b,
    pair_OpIndex_ptr_OpIndex_ptr, pair_OpIndex_ptr_ptr_OpIndex_ptr_ptr, pair_PooledPage_ptr_PooledPage_ptr,
    pair_PreFinalizer_ptr_f8c2, pair_Sampler_ptr_ptr_Sampler_ptr_ptr, pair_String16_ptr_String16_ptr,
    pair_Tagged_String__i32, pair_Tree_ptr_ptr_Tree_ptr_ptr, pair_UseInterval_ptr_UseInterval_ptr,
    pair_V_Object_ptr_V_Object_ptr, pair_ValueType_ptr_ValueType_ptr, pair_Value_ptr_Value_ptr,
    pair_WasmCode_ptr_ptr_5553, pair_WasmExport_ptr_WasmExport_ptr, pair_Zone_ptr_ptr_Zone_ptr_ptr, pair_a1d8,
    pair_a306, pair_a33b, pair_a52e, pair_a7af, pair_a807, pair_ad34, pair_af27, pair_b127, pair_b1d7, pair_b228,
    pair_b409, pair_b479, pair_b4db, pair_b4f1, pair_b77e, pair_b935, pair_ba0b, pair_baac, pair_bb56, pair_bc78,
    pair_bccf, pair_bd6d, pair_bd98, pair_bdfe, pair_bfae, pair_c2e0, pair_c436, pair_c495, pair_c4be, pair_c4e9,
    pair_c55c, pair_c5df, pair_c89c, pair_c9f4, pair_cab7, pair_cb2b, pair_cbb5, pair_ccd6, pair_cdc2, pair_ce03,
    pair_cfd4, pair_cff2, pair_const_PendingAssessment_ptr_i32, pair_const_Sample_ptr_ef66,
    pair_const_Type_ptr_const_Type_ptr, pair_const_f32_ptr_const_f32_ptr, pair_const_f64_ptr_const_f64_ptr,
    pair_const_fn_ptr_const_fn_ptr, pair_const_i32_ptr_const_i32_ptr, pair_const_i8_ptr_ptr_0ada,
    pair_const_u32_ptr_const_u32_ptr, pair_const_u8_ptr_const_u8_ptr, pair_const_usize_ptr_const_usize_ptr, pair_d16d,
    pair_d3de, pair_d6e0, pair_d728, pair_d7e9, pair_d7fe, pair_d80f, pair_d93e, pair_d9a8, pair_dfd1, pair_e14c,
    pair_e182, pair_e338, pair_e682, pair_e6dd, pair_ec57, pair_ed52, pair_ee0b, pair_eff2, pair_f05e,
    pair_f32_ptr_f32_ptr, pair_f46b, pair_f64_ptr_f64_ptr, pair_f702, pair_f804, pair_f82c, pair_f8e8, pair_fe5a,
    pair_ffb5, pair_fn_ptr_fn_ptr, pair_i32_Node_ptr, pair_i32_V8StackTraceId, pair_i32_ptr_i32_ptr,
    pair_i32_ptr_ptr_i32_ptr_ptr, pair_i32_usize, pair_i8_ptr_i8_ptr, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8, pair_u16_ptr_u16_ptr, pair_u32_ptr_u32_ptr, pair_u8_ptr_u8_ptr,
    pair_usize_const_i8_ptr, pair_usize_ptr_ptr_usize_ptr_ptr, pair_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__vector::vector::{vector_DeserializationUnit, vector_ValueType, vector_u8};
use crate::src::copies::lib::deque::{__deque_iterator_31f5, __deque_iterator_fe89};
use crate::src::copies::lib::tuple::{tuple_ValueNode_ptr_i32, tuple_const_i8_ptr_0dbc, tuple_const_i8_ptr_601b};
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
use crate::src::objects::js_date_time_format::{PatternItem, PatternMap};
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
pub unsafe fn __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_e98be(
    __first: *mut *mut Formatter_State,
    __last: *mut *mut Formatter_State,
) -> __Cr_pair_State_ptr_ptr_State_ptr_ptr_ada6c {
    __Cr_pair_State_ptr_ptr_State_ptr_ptr_ada6c::new_State_ptr_ptr_State_ptr_ptr_0(
        __unwrap_iter_State_ptr_ptr_2f75(__first),
        __unwrap_iter_State_ptr_ptr_2f75(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_i8_ptr_i8_ptr(__first: *mut i8, __last: *mut i8) -> pair_i8_ptr_i8_ptr {
    pair_i8_ptr_i8_ptr::new_i8_ptr_i8_ptr_0(__unwrap_iter_i8_ptr_c87f(__first), __unwrap_iter_i8_ptr_c87f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_u16_ptr_u16_ptr(__first: *mut u16, __last: *mut u16) -> pair_u16_ptr_u16_ptr {
    pair_u16_ptr_u16_ptr::new_u16_ptr_u16_ptr_0(__unwrap_iter_u16_ptr_cd74(__first), __unwrap_iter_u16_ptr_cd74(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_i8_ptr_ptr_6af6(
    __first: *const *const i8,
    __last: *const *const i8,
) -> pair_const_i8_ptr_ptr_0ada {
    pair_const_i8_ptr_ptr_0ada::new_const_i8_ptr_ptr_652d(
        __unwrap_iter_const_i8_ptr_ptr_ac87(__first),
        __unwrap_iter_const_i8_ptr_ptr_ac87(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_1d9da(
    __first: *const u16,
    __last: *const u16,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_df0da {
    __Cr_pair_const_u16_ptr_const_u16_ptr_df0da::new_const_u16_ptr_const_u16_ptr_0(
        __unwrap_iter_const_u16_ptr_46ed(__first),
        __unwrap_iter_const_u16_ptr_46ed(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_f64_ptr_const_f64_ptr(
    __first: *const f64,
    __last: *const f64,
) -> pair_const_f64_ptr_const_f64_ptr {
    pair_const_f64_ptr_const_f64_ptr::new_const_f64_ptr_const_f64_ptr_0(
        __unwrap_iter_const_f64_ptr_4b29(__first),
        __unwrap_iter_const_f64_ptr_4b29(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_f32_ptr_const_f32_ptr(
    __first: *const f32,
    __last: *const f32,
) -> pair_const_f32_ptr_const_f32_ptr {
    pair_const_f32_ptr_const_f32_ptr::new_const_f32_ptr_const_f32_ptr_0(
        __unwrap_iter_const_f32_ptr_b7ac(__first),
        __unwrap_iter_const_f32_ptr_b7ac(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_cbfd(__first: *const UnicodeString, __last: *const UnicodeString) -> pair_733d {
    pair_733d::new_227e(__unwrap_iter_c7f5(__first), __unwrap_iter_c7f5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_i32_ptr_const_i32_ptr(
    __first: *const i32,
    __last: *const i32,
) -> pair_const_i32_ptr_const_i32_ptr {
    pair_const_i32_ptr_const_i32_ptr::new_const_i32_ptr_const_i32_ptr_0(
        __unwrap_iter_const_i32_ptr_d508(__first),
        __unwrap_iter_const_i32_ptr_d508(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_f98d(__first: *const csub_match, __last: *const csub_match) -> pair_2b32 {
    pair_2b32::new_a05c(__unwrap_iter_ff7d(__first), __unwrap_iter_ff7d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4532(__first: *const pair_i32_i32, __last: *const pair_i32_i32) -> pair_8f0e {
    pair_8f0e::new_cfa0(__unwrap_iter_75b2(__first), __unwrap_iter_75b2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_70da(
    __first: *const pair_span_const_u8_span_const_u8,
    __last: *const pair_span_const_u8_span_const_u8,
) -> pair_b127 {
    pair_b127::new_8d5a(__unwrap_iter_7eb3(__first), __unwrap_iter_7eb3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_28dd(
    __first: *const __Cr_pair_span_const_u8_member_5423f,
    __last: *const __Cr_pair_span_const_u8_member_5423f,
) -> pair_2db6 {
    pair_2db6::new_c931(__unwrap_iter_c47e(__first), __unwrap_iter_c47e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_afcf(
    __first: *const __Cr_pair_span_const_u8_member_1a949,
    __last: *const __Cr_pair_span_const_u8_member_1a949,
) -> pair_ccd6 {
    pair_ccd6::new_c6d4(__unwrap_iter_8fad(__first), __unwrap_iter_8fad(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3cc8(
    __first: *const __Cr_pair_span_const_u8_member_f376f,
    __last: *const __Cr_pair_span_const_u8_member_f376f,
) -> pair_65ce {
    pair_65ce::new_2e93(__unwrap_iter_7827(__first), __unwrap_iter_7827(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e122(
    __first: *const __Cr_pair_span_const_u8_member_220ec,
    __last: *const __Cr_pair_span_const_u8_member_220ec,
) -> pair_b479 {
    pair_b479::new_826a(__unwrap_iter_85a9(__first), __unwrap_iter_85a9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_96f8(
    __first: *const __Cr_pair_span_const_u8_member_1bc98,
    __last: *const __Cr_pair_span_const_u8_member_1bc98,
) -> pair_e182 {
    pair_e182::new_9974(__unwrap_iter_eac3(__first), __unwrap_iter_eac3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0951(
    __first: *const __Cr_pair_span_const_u8_member_022b3,
    __last: *const __Cr_pair_span_const_u8_member_022b3,
) -> pair_1d27 {
    pair_1d27::new_0bfc(__unwrap_iter_47df(__first), __unwrap_iter_47df(__last))
}

#[inline]
pub unsafe fn __unwrap_range_af7c(__first: *const pair_string_string, __last: *const pair_string_string) -> pair_0ef7 {
    pair_0ef7::new_7d87(__unwrap_iter_6f95(__first), __unwrap_iter_6f95(__last))
}

#[inline]
pub unsafe fn __unwrap_range_58b3(
    __first: *const pair_usize_const_i8_ptr,
    __last: *const pair_usize_const_i8_ptr,
) -> pair_326f {
    pair_326f::new_549b(__unwrap_iter_ea61(__first), __unwrap_iter_ea61(__last))
}

#[inline]
pub unsafe fn __unwrap_range_30de(
    __first: *const pair_Handle_String__Handle_Object,
    __last: *const pair_Handle_String__Handle_Object,
) -> pair_051a {
    pair_051a::new_6a42(__unwrap_iter_4e36(__first), __unwrap_iter_4e36(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d6cc(
    __first: *const __Cr_pair_fn_void_ptr_77475,
    __last: *const __Cr_pair_fn_void_ptr_77475,
) -> pair_c4be {
    pair_c4be::new_27a0(__unwrap_iter_6b33(__first), __unwrap_iter_6b33(__last))
}

#[inline]
pub unsafe fn __unwrap_range_56d9(
    __first: *const shared_ptr_Global_Value,
    __last: *const shared_ptr_Global_Value,
) -> pair_73eb {
    pair_73eb::new_9064(__unwrap_iter_9641(__first), __unwrap_iter_9641(__last))
}

#[inline]
pub unsafe fn __unwrap_range_dbfa(
    __first: *const shared_ptr_StackFrame,
    __last: *const shared_ptr_StackFrame,
) -> pair_cff2 {
    pair_cff2::new_5163(__unwrap_iter_48c9(__first), __unwrap_iter_48c9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_string_ptr_d7c9(
    __first: *const string,
    __last: *const string,
) -> pair_const_string_ptr_be35 {
    pair_const_string_ptr_be35::new_const_string_ptr_966c(
        __unwrap_iter_const_string_ptr_981d(__first),
        __unwrap_iter_const_string_ptr_981d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_4d35(
    __first: *const tuple_const_i8_ptr_601b,
    __last: *const tuple_const_i8_ptr_601b,
) -> pair_374c {
    pair_374c::new_f423(__unwrap_iter_e7d7(__first), __unwrap_iter_e7d7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ffc9(
    __first: *const tuple_const_i8_ptr_0dbc,
    __last: *const tuple_const_i8_ptr_0dbc,
) -> pair_043c {
    pair_043c::new_4af0(__unwrap_iter_2770(__first), __unwrap_iter_2770(__last))
}

#[inline]
pub unsafe fn __unwrap_range_066b(__first: *const vector_u8, __last: *const vector_u8) -> pair_08ee {
    pair_08ee::new_c8ec(__unwrap_iter_4e20(__first), __unwrap_iter_4e20(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a12b(__first: *const vector_ValueType, __last: *const vector_ValueType) -> pair_1477 {
    pair_1477::new_dfb6(__unwrap_iter_1ea7(__first), __unwrap_iter_1ea7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_u8_ptr_const_u8_ptr(
    __first: *const u8,
    __last: *const u8,
) -> pair_const_u8_ptr_const_u8_ptr {
    pair_const_u8_ptr_const_u8_ptr::new_const_u8_ptr_const_u8_ptr_0(
        __unwrap_iter_const_u8_ptr_e654(__first),
        __unwrap_iter_const_u8_ptr_e654(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_u32_ptr_const_u32_ptr(
    __first: *const u32,
    __last: *const u32,
) -> pair_const_u32_ptr_const_u32_ptr {
    pair_const_u32_ptr_const_u32_ptr::new_const_u32_ptr_const_u32_ptr_0(
        __unwrap_iter_const_u32_ptr_415b(__first),
        __unwrap_iter_const_u32_ptr_415b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_usize_ptr_const_usize_ptr(
    __first: *const usize,
    __last: *const usize,
) -> pair_const_usize_ptr_const_usize_ptr {
    pair_const_usize_ptr_const_usize_ptr::new_const_usize_ptr_e64f(
        __unwrap_iter_const_usize_ptr_c343(__first),
        __unwrap_iter_const_usize_ptr_c343(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_const_u16_ptr_const_u16_ptr_u16_ptr_u16_ptr_35_9d3ca(
    __first: *const u16,
    __last: *const u16,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_const_u16_ptr_const_u16_ptr_0(
        __unwrap_iter_const_u16_ptr_97a7(__first),
        __unwrap_iter_const_u16_ptr_97a7(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2c1e(
    __first: *const AllocationProfile_Allocation,
    __last: *const AllocationProfile_Allocation,
) -> pair_f702 {
    pair_f702::new_3824(__unwrap_iter_ff9b(__first), __unwrap_iter_ff9b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_Sample_ptr_fb76(
    __first: *const AllocationProfile_Sample,
    __last: *const AllocationProfile_Sample,
) -> pair_const_Sample_ptr_ef66 {
    pair_const_Sample_ptr_ef66::new_const_Sample_ptr_1b36(
        __unwrap_iter_const_Sample_ptr_3d72(__first),
        __unwrap_iter_const_Sample_ptr_3d72(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_a5d4(
    __first: *const CpuProfileDeoptFrame,
    __last: *const CpuProfileDeoptFrame,
) -> pair_66f8 {
    pair_66f8::new_b9b1(__unwrap_iter_bd70(__first), __unwrap_iter_bd70(__last))
}

#[inline]
pub unsafe fn __unwrap_range_02bc(
    __first: *const Isolate_UseCounterFeature,
    __last: *const Isolate_UseCounterFeature,
) -> pair_2805 {
    pair_2805::new_4892(__unwrap_iter_4542(__first), __unwrap_iter_4542(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0efd(
    __first: *const DiscriminatedUnion_f0d8,
    __last: *const DiscriminatedUnion_f0d8,
) -> pair_6868 {
    pair_6868::new_a43b(__unwrap_iter_b8c2(__first), __unwrap_iter_b8c2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d8bc(__first: *const PatternItem, __last: *const PatternItem) -> pair_cb2b {
    pair_cb2b::new_1cf0(__unwrap_iter_146d(__first), __unwrap_iter_146d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cf40(__first: *const PatternMap, __last: *const PatternMap) -> pair_3fff {
    pair_3fff::new_dd91(__unwrap_iter_0b0e(__first), __unwrap_iter_0b0e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b16a(
    __first: *const CodeEntryAndPosition,
    __last: *const CodeEntryAndPosition,
) -> pair_25ff {
    pair_25ff::new_43bc(__unwrap_iter_dee6(__first), __unwrap_iter_dee6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0acb(__first: *const CoverageBlock, __last: *const CoverageBlock) -> pair_cbb5 {
    pair_cbb5::new_094c(__unwrap_iter_c498(__first), __unwrap_iter_c498(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8da9(
    __first: *const DirectHandleUnchecked_JSMessageObject,
    __last: *const DirectHandleUnchecked_JSMessageObject,
) -> pair_3567 {
    pair_3567::new_1fbe(__unwrap_iter_4ce6(__first), __unwrap_iter_4ce6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6c2d(
    __first: *const DirectHandleUnchecked_SourceTextModule,
    __last: *const DirectHandleUnchecked_SourceTextModule,
) -> pair_d93e {
    pair_d93e::new_ae70(__unwrap_iter_4ec2(__first), __unwrap_iter_4ec2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9b1f(
    __first: *const LocalUnchecked_Message,
    __last: *const LocalUnchecked_Message,
) -> pair_0473 {
    pair_0473::new_e1b3(__unwrap_iter_a0f4(__first), __unwrap_iter_a0f4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ada3(
    __first: *const LocalUnchecked_Module,
    __last: *const LocalUnchecked_Module,
) -> pair_64b9 {
    pair_64b9::new_27f7(__unwrap_iter_4d97(__first), __unwrap_iter_4d97(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8d03(
    __first: *const MachineRepresentation,
    __last: *const MachineRepresentation,
) -> pair_cfd4 {
    pair_cfd4::new_f6cd(__unwrap_iter_5c45(__first), __unwrap_iter_5c45(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fdd1(__first: *const MachineType, __last: *const MachineType) -> pair_c5df {
    pair_c5df::new_7335(__unwrap_iter_c4ad(__first), __unwrap_iter_c4ad(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4374(__first: *const PinnedObjectEntry, __last: *const PinnedObjectEntry) -> pair_80a1 {
    pair_80a1::new_5865(__unwrap_iter_dfd5(__first), __unwrap_iter_dfd5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0b4f(
    __first: *const SerializeEmbedderFieldsCallback,
    __last: *const SerializeEmbedderFieldsCallback,
) -> pair_3faa {
    pair_3faa::new_774a(__unwrap_iter_2be0(__first), __unwrap_iter_2be0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fa2d(__first: *const Tagged_Context, __last: *const Tagged_Context) -> pair_1a2e {
    pair_1a2e::new_4bb3(__unwrap_iter_8858(__first), __unwrap_iter_8858(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2450(__first: *const CaseInfo, __last: *const CaseInfo) -> pair_c2e0 {
    pair_c2e0::new_d210(__unwrap_iter_1762(__first), __unwrap_iter_1762(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_Type_ptr_const_Type_ptr(
    __first: *const Type,
    __last: *const Type,
) -> pair_const_Type_ptr_const_Type_ptr {
    pair_const_Type_ptr_const_Type_ptr::new_const_Type_ptr_const_Type_ptr_0(
        __unwrap_iter_const_Type_ptr_a605(__first),
        __unwrap_iter_const_Type_ptr_a605(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_35_16141(
    __first: *mut *const Block,
    __last: *mut *const Block,
) -> __Cr_pair_Block_ptr_ptr_Block_ptr_ptr_5bd96 {
    __Cr_pair_Block_ptr_ptr_Block_ptr_ptr_5bd96::new_Block_ptr_ptr_Block_ptr_ptr_0(
        __unwrap_iter_Block_ptr_ptr_e8aa(__first),
        __unwrap_iter_Block_ptr_ptr_e8aa(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_34ef(__first: *const Interval, __last: *const Interval) -> pair_d7fe {
    pair_d7fe::new_ac2c(__unwrap_iter_59a7(__first), __unwrap_iter_59a7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_20fd(__first: *const ModuleTypeIndex, __last: *const ModuleTypeIndex) -> pair_39df {
    pair_39df::new_78a7(__unwrap_iter_54f7(__first), __unwrap_iter_54f7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8e37(__first: *const ValueKind, __last: *const ValueKind) -> pair_b935 {
    pair_b935::new_90b9(__unwrap_iter_6c3f(__first), __unwrap_iter_6c3f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6bf8(__first: *const ValueType, __last: *const ValueType) -> pair_a33b {
    pair_a33b::new_2639(__unwrap_iter_da30(__first), __unwrap_iter_da30(__last))
}

#[inline]
pub unsafe fn __unwrap_range_db21(__first: *const WasmExport, __last: *const WasmExport) -> pair_0746 {
    pair_0746::new_ebc8(__unwrap_iter_750e(__first), __unwrap_iter_750e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4ac5(__first: *const String16, __last: *const String16) -> pair_bfae {
    pair_bfae::new_1523(__unwrap_iter_6618(__first), __unwrap_iter_6618(__last))
}

#[inline]
pub unsafe fn __unwrap_range_BasePage_ptr_ptr_b646(
    __first: *mut *mut BasePage,
    __last: *mut *mut BasePage,
) -> pair_BasePage_ptr_ptr_2861 {
    pair_BasePage_ptr_ptr_2861::new_BasePage_ptr_ptr_36c5(
        __unwrap_iter_BasePage_ptr_ptr_bf0f(__first),
        __unwrap_iter_BasePage_ptr_ptr_bf0f(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_c9f1(
    __first: *mut BasicPersistent_MicrotaskQueue_1c92,
    __last: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> pair_fe5a {
    pair_fe5a::new_a886(__unwrap_iter_42c4(__first), __unwrap_iter_42c4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_HeapBase_ptr_ptr_7693(
    __first: *mut *mut HeapBase,
    __last: *mut *mut HeapBase,
) -> pair_HeapBase_ptr_ptr_a1d3 {
    pair_HeapBase_ptr_ptr_a1d3::new_HeapBase_ptr_ptr_b283(
        __unwrap_iter_HeapBase_ptr_ptr_6fe0(__first),
        __unwrap_iter_HeapBase_ptr_ptr_6fe0(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_7c4c(__first: *mut *mut MoveListener, __last: *mut *mut MoveListener) -> pair_2f5a {
    pair_2f5a::new_6493(__unwrap_iter_927a(__first), __unwrap_iter_927a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_PreFinalizer_ptr_293a(
    __first: *mut PreFinalizer,
    __last: *mut PreFinalizer,
) -> pair_PreFinalizer_ptr_f8c2 {
    pair_PreFinalizer_ptr_f8c2::new_PreFinalizer_ptr_36e8(
        __unwrap_iter_PreFinalizer_ptr_ffa8(__first),
        __unwrap_iter_PreFinalizer_ptr_ffa8(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_3140(
    __first: *mut *mut StatsCollector_AllocationObserver,
    __last: *mut *mut StatsCollector_AllocationObserver,
) -> pair_36ae {
    pair_36ae::new_6c96(__unwrap_iter_cb76(__first), __unwrap_iter_cb76(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b355(
    __first: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __last: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> pair_ee0b {
    pair_ee0b::new_90bc(__unwrap_iter_5e56(__first), __unwrap_iter_5e56(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f64_ptr_f64_ptr(__first: *mut f64, __last: *mut f64) -> pair_f64_ptr_f64_ptr {
    pair_f64_ptr_f64_ptr::new_f64_ptr_f64_ptr_0(__unwrap_iter_f64_ptr_78d3(__first), __unwrap_iter_f64_ptr_78d3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f32_ptr_f32_ptr(__first: *mut f32, __last: *mut f32) -> pair_f32_ptr_f32_ptr {
    pair_f32_ptr_f32_ptr::new_f32_ptr_f32_ptr_0(__unwrap_iter_f32_ptr_c86e(__first), __unwrap_iter_f32_ptr_c86e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_i32_ptr_ptr_i32_ptr_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
) -> pair_i32_ptr_ptr_i32_ptr_ptr {
    pair_i32_ptr_ptr_i32_ptr_ptr::new_i32_ptr_ptr_i32_ptr_ptr_0(
        __unwrap_iter_i32_ptr_ptr_7e1d(__first),
        __unwrap_iter_i32_ptr_ptr_7e1d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_i32_ptr_i32_ptr(__first: *mut i32, __last: *mut i32) -> pair_i32_ptr_i32_ptr {
    pair_i32_ptr_i32_ptr::new_i32_ptr_i32_ptr_0(__unwrap_iter_i32_ptr_75bc(__first), __unwrap_iter_i32_ptr_75bc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c03f(
    __first: __bit_iterator___bitset_2_128_0,
    __last: __bit_iterator___bitset_2_128_0,
) -> pair_8d0d {
    pair_8d0d::new_1206(__unwrap_iter_5a9d(__first), __unwrap_iter_5a9d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_82d1(__first: __deque_iterator_fe89, __last: __deque_iterator_fe89) -> pair_8229 {
    pair_8229::new_b103(__unwrap_iter_366b(__first), __unwrap_iter_366b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e995(__first: __deque_iterator_31f5, __last: __deque_iterator_31f5) -> pair_baac {
    pair_baac::new_f6db(__unwrap_iter_147e(__first), __unwrap_iter_147e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9e2c(
    __first: __hash_const_iterator_fc21,
    __last: __hash_const_iterator_fc21,
) -> pair_d9a8 {
    pair_d9a8::new_415e(__unwrap_iter_e763(__first), __unwrap_iter_e763(__last))
}

#[inline]
pub unsafe fn __unwrap_range_47f5(__first: *mut *mut __state_i8, __last: *mut *mut __state_i8) -> pair_bb56 {
    pair_bb56::new_3db9(__unwrap_iter_8e94(__first), __unwrap_iter_8e94(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a07e(
    __first: __tree_const_iterator_i32_50d3,
    __last: __tree_const_iterator_i32_50d3,
) -> pair_714a {
    pair_714a::new_2d52(__unwrap_iter_8add(__first), __unwrap_iter_8add(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b324(__first: __wrap_iter_i8_ptr, __last: __wrap_iter_i8_ptr) -> pair_i8_ptr_i8_ptr {
    pair_i8_ptr_i8_ptr::new_i8_ptr_i8_ptr_0(__unwrap_iter_4941(__first), __unwrap_iter_4941(__last))
}

#[inline]
pub unsafe fn __unwrap_range_93a3(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
) -> pair_const_i8_ptr_const_i8_ptr {
    pair_const_i8_ptr_const_i8_ptr::__Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_85b68(
        __unwrap_iter_110d(__first),
        __unwrap_iter_110d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_47ff(__first: __wrap_iter_6549, __last: __wrap_iter_6549) -> pair_b127 {
    pair_b127::new_8d5a(__unwrap_iter_82b6(__first), __unwrap_iter_82b6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7f66(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
) -> pair_const_string_ptr_be35 {
    pair_const_string_ptr_be35::new_const_string_ptr_966c(__unwrap_iter_bcc3(__first), __unwrap_iter_bcc3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5e81(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
) -> pair_5f16 {
    pair_5f16::new_5035(__unwrap_iter_43e6(__first), __unwrap_iter_43e6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_98eb(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
) -> pair_const_u8_ptr_const_u8_ptr {
    pair_const_u8_ptr_const_u8_ptr::new_const_u8_ptr_const_u8_ptr_0(
        __unwrap_iter_4975(__first),
        __unwrap_iter_4975(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_f78f(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> __Cr_pair_const_u16_ptr_const_u16_ptr_949bb {
    __Cr_pair_const_u16_ptr_const_u16_ptr_949bb::new_const_u16_ptr_const_u16_ptr_0(
        __unwrap_iter_5b39(__first),
        __unwrap_iter_5b39(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2e1b(__first: __wrap_iter_769d, __last: __wrap_iter_769d) -> pair_6868 {
    pair_6868::new_a43b(__unwrap_iter_af6d(__first), __unwrap_iter_af6d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2d6f(
    __first: __wrap_iter_BasePage_ptr_ptr,
    __last: __wrap_iter_BasePage_ptr_ptr,
) -> pair_BasePage_ptr_ptr_2861 {
    pair_BasePage_ptr_ptr_2861::new_BasePage_ptr_ptr_36c5(__unwrap_iter_0f73(__first), __unwrap_iter_0f73(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6b0a(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
) -> pair_string_ptr_string_ptr {
    pair_string_ptr_string_ptr::__Cr_new_string_ptr_string_ptr_0_string_ptr_ref_string_ptr_ref_155_e5440(
        __unwrap_iter_5fb6(__first),
        __unwrap_iter_5fb6(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_1276(__first: __wrap_iter_545b, __last: __wrap_iter_545b) -> pair_923c {
    pair_923c::new_0246(__unwrap_iter_8349(__first), __unwrap_iter_8349(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e309(__first: __wrap_iter_u8_ptr, __last: __wrap_iter_u8_ptr) -> pair_u8_ptr_u8_ptr {
    pair_u8_ptr_u8_ptr::new_u8_ptr_u8_ptr_0(__unwrap_iter_0d20(__first), __unwrap_iter_0d20(__last))
}

#[inline]
pub unsafe fn __unwrap_range_db3f(
    __first: __wrap_iter_MemoryRange_ptr,
    __last: __wrap_iter_MemoryRange_ptr,
) -> pair_MemoryRange_ptr_MemoryRange_ptr {
    pair_MemoryRange_ptr_MemoryRange_ptr::new_MemoryRange_ptr_2d2c(
        __unwrap_iter_4500(__first),
        __unwrap_iter_4500(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_deaf(
    __first: __wrap_iter_AddressRegion_ptr,
    __last: __wrap_iter_AddressRegion_ptr,
) -> pair_dfd1 {
    pair_dfd1::new_0fd0(__unwrap_iter_ad1d(__first), __unwrap_iter_ad1d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2da3(
    __first: __wrap_iter_Tagged_HeapObject_ptr,
    __last: __wrap_iter_Tagged_HeapObject_ptr,
) -> pair_174c {
    pair_174c::new_d81c(__unwrap_iter_70d9(__first), __unwrap_iter_70d9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d308(
    __first: __wrap_iter_CaseInfo_ptr,
    __last: __wrap_iter_CaseInfo_ptr,
) -> pair_CaseInfo_ptr_CaseInfo_ptr {
    pair_CaseInfo_ptr_CaseInfo_ptr::new_CaseInfo_ptr_CaseInfo_ptr_0(
        __unwrap_iter_800a(__first),
        __unwrap_iter_800a(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_cf50(
    __first: __wrap_iter_WasmCompilationUnit_ptr,
    __last: __wrap_iter_WasmCompilationUnit_ptr,
) -> pair_c495 {
    pair_c495::new_e8d3(__unwrap_iter_7cff(__first), __unwrap_iter_7cff(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4be7(
    __first: __wrap_iter_WasmExport_ptr,
    __last: __wrap_iter_WasmExport_ptr,
) -> pair_WasmExport_ptr_WasmExport_ptr {
    pair_WasmExport_ptr_WasmExport_ptr::new_WasmExport_ptr_WasmExport_ptr_0(
        __unwrap_iter_739e(__first),
        __unwrap_iter_739e(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_fdb6(
    __first: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __last: move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> pair_b77e {
    pair_b77e::new_85f8(__unwrap_iter_6a9c(__first), __unwrap_iter_6a9c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ce35(__first: move_iterator_1808, __last: move_iterator_1808) -> pair_9fd5 {
    pair_9fd5::new_c94f(__unwrap_iter_637e(__first), __unwrap_iter_637e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7f26(
    __first: move_iterator___wrap_iter_PooledPage_ptr,
    __last: move_iterator___wrap_iter_PooledPage_ptr,
) -> pair_bccf {
    pair_bccf::new_25cf(__unwrap_iter_ba97(__first), __unwrap_iter_ba97(__last))
}

#[inline]
pub unsafe fn __unwrap_range_dd83(__first: move_iterator_9eee, __last: move_iterator_9eee) -> pair_f46b {
    pair_f46b::new_a2cf(__unwrap_iter_0915(__first), __unwrap_iter_0915(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2ae5(__first: move_iterator_02cd, __last: move_iterator_02cd) -> pair_3db7 {
    pair_3db7::new_e388(__unwrap_iter_7939(__first), __unwrap_iter_7939(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f98a(
    __first: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __last: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> pair_7f80 {
    pair_7f80::new_1a03(__unwrap_iter_6075(__first), __unwrap_iter_6075(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6a2d(__first: *mut pair_i32_usize, __last: *mut pair_i32_usize) -> pair_e338 {
    pair_e338::new_b92f(__unwrap_iter_0774(__first), __unwrap_iter_0774(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d311(__first: *mut pair_i32_Node_ptr, __last: *mut pair_i32_Node_ptr) -> pair_f8e8 {
    pair_f8e8::new_4f57(__unwrap_iter_a9e0(__first), __unwrap_iter_a9e0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f2b3(
    __first: *mut *mut pair_i32_V8StackTraceId,
    __last: *mut *mut pair_i32_V8StackTraceId,
) -> pair_4817 {
    pair_4817::new_7e40(__unwrap_iter_32b2(__first), __unwrap_iter_32b2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c895(
    __first: *mut pair_span_const_u8_span_const_u8,
    __last: *mut pair_span_const_u8_span_const_u8,
) -> pair_1029 {
    pair_1029::new_619f(__unwrap_iter_41dc(__first), __unwrap_iter_41dc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_097d(
    __first: *mut pair_span_const_u8_f2cd,
    __last: *mut pair_span_const_u8_f2cd,
) -> pair_90b0 {
    pair_90b0::new_c49b(__unwrap_iter_05b5(__first), __unwrap_iter_05b5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6451(
    __first: *mut __Cr_pair_fn_void_ptr_0232b,
    __last: *mut __Cr_pair_fn_void_ptr_0232b,
) -> pair_b4f1 {
    pair_b4f1::new_4217(__unwrap_iter_f5a4(__first), __unwrap_iter_f5a4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_bdf1(
    __first: *mut *mut pair_usize_usize,
    __last: *mut *mut pair_usize_usize,
) -> pair_7c88 {
    pair_7c88::new_178a(__unwrap_iter_eec3(__first), __unwrap_iter_eec3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ae5a(
    __first: *mut pair_InstanceType_MapRef,
    __last: *mut pair_InstanceType_MapRef,
) -> pair_574f {
    pair_574f::new_d0e7(__unwrap_iter_38fc(__first), __unwrap_iter_38fc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_485c(
    __first: *mut *mut pair_Tagged_String__i32,
    __last: *mut *mut pair_Tagged_String__i32,
) -> pair_231b {
    pair_231b::new_8ac9(__unwrap_iter_5132(__first), __unwrap_iter_5132(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f881(
    __first: *mut *mut pair_Nestability_unique_ptr_Task,
    __last: *mut *mut pair_Nestability_unique_ptr_Task,
) -> pair_e682 {
    pair_e682::new_1d50(__unwrap_iter_f9cb(__first), __unwrap_iter_f9cb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2207(
    __first: *mut pair_Nestability_unique_ptr_Task,
    __last: *mut pair_Nestability_unique_ptr_Task,
) -> pair_cdc2 {
    pair_cdc2::new_8529(__unwrap_iter_8303(__first), __unwrap_iter_8303(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0323(
    __first: *mut __Cr_pair_fn_void_ptr_b2c61,
    __last: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> pair_a52e {
    pair_a52e::new_9eac(__unwrap_iter_76ec(__first), __unwrap_iter_76ec(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6988(
    __first: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> pair_4e30 {
    pair_4e30::new_a04f(__unwrap_iter_ac75(__first), __unwrap_iter_ac75(__last))
}

#[inline]
pub unsafe fn __unwrap_range_590f(
    __first: *mut __Cr_pair_fn_void_ptr_77475,
    __last: *mut __Cr_pair_fn_void_ptr_77475,
) -> pair_bdfe {
    pair_bdfe::new_2e23(__unwrap_iter_4bb7(__first), __unwrap_iter_4bb7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4bb3(
    __first: reverse_iterator_pair_i32_Node_ptr_ptr,
    __last: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> pair_9ca4 {
    pair_9ca4::new_e002(__unwrap_iter_a850(__first), __unwrap_iter_a850(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7f8a(__first: reverse_iterator_1bb5, __last: reverse_iterator_1bb5) -> pair_bd98 {
    pair_bd98::new_a234(__unwrap_iter_29db(__first), __unwrap_iter_29db(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0672(__first: reverse_iterator_ca97, __last: reverse_iterator_ca97) -> pair_48cc {
    pair_48cc::new_6f85(__unwrap_iter_b5a9(__first), __unwrap_iter_b5a9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1d2f(
    __first: reverse_iterator_CaseInfo_ptr,
    __last: reverse_iterator_CaseInfo_ptr,
) -> pair_8553 {
    pair_8553::new_83c4(__unwrap_iter_39a7(__first), __unwrap_iter_39a7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d1c2(__first: reverse_iterator_Case_ptr, __last: reverse_iterator_Case_ptr) -> pair_ec57 {
    pair_ec57::new_1fa8(__unwrap_iter_e659(__first), __unwrap_iter_e659(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d200(
    __first: reverse_iterator_Tree_ptr_ptr,
    __last: reverse_iterator_Tree_ptr_ptr,
) -> pair_33b6 {
    pair_33b6::new_7ce0(__unwrap_iter_a5ad(__first), __unwrap_iter_a5ad(__last))
}

#[inline]
pub unsafe fn __unwrap_range_88ea(
    __first: reverse_iterator_WasmExport_ptr,
    __last: reverse_iterator_WasmExport_ptr,
) -> pair_d728 {
    pair_d728::new_3ee1(__unwrap_iter_ebf1(__first), __unwrap_iter_ebf1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3af8(
    __first: *mut shared_ptr_StackFrame,
    __last: *mut shared_ptr_StackFrame,
) -> pair_5612 {
    pair_5612::new_99c4(__unwrap_iter_75ac(__first), __unwrap_iter_75ac(__last))
}

#[inline]
pub unsafe fn __unwrap_range_string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
) -> pair_string_ptr_string_ptr {
    pair_string_ptr_string_ptr::__Cr_new_string_ptr_string_ptr_0_string_ptr_ref_string_ptr_ref_155_e5440(
        __unwrap_iter_string_ptr_a0a5(__first),
        __unwrap_iter_string_ptr_a0a5(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_25e0(
    __first: *mut tuple_ValueNode_ptr_i32,
    __last: *mut tuple_ValueNode_ptr_i32,
) -> pair_1031 {
    pair_1031::new_7b15(__unwrap_iter_ed7a(__first), __unwrap_iter_ed7a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_412f(
    __first: *mut unique_ptr_array_PersistentNode_256,
    __last: *mut unique_ptr_array_PersistentNode_256,
) -> pair_60c0 {
    pair_60c0::new_b866(__unwrap_iter_d2c3(__first), __unwrap_iter_d2c3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c789(
    __first: *mut *mut unique_ptr_IdleTask,
    __last: *mut *mut unique_ptr_IdleTask,
) -> pair_1854 {
    pair_1854::new_2b6e(__unwrap_iter_6a0c(__first), __unwrap_iter_6a0c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2210(
    __first: *mut *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> pair_a1d8 {
    pair_a1d8::new_4248(__unwrap_iter_d1f3(__first), __unwrap_iter_d1f3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c433(
    __first: *mut __Cr_unique_ptr_Task_abff1,
    __last: *mut __Cr_unique_ptr_Task_abff1,
) -> pair_e14c {
    pair_e14c::new_8a54(__unwrap_iter_9796(__first), __unwrap_iter_9796(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5308(
    __first: *mut unique_ptr_CpuProfile,
    __last: *mut unique_ptr_CpuProfile,
) -> pair_c55c {
    pair_c55c::new_ef60(__unwrap_iter_f9a7(__first), __unwrap_iter_f9a7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8587(
    __first: *mut unique_ptr_HeapSnapshot,
    __last: *mut unique_ptr_HeapSnapshot,
) -> pair_8b01 {
    pair_8b01::new_aba3(__unwrap_iter_cf6c(__first), __unwrap_iter_cf6c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0bec(
    __first: *mut *mut unique_ptr_TurbofanCompilationJob,
    __last: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> pair_ffb5 {
    pair_ffb5::new_2dd0(__unwrap_iter_f2b9(__first), __unwrap_iter_f2b9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ebe8(
    __first: *mut *mut unique_ptr_DelayedEventBase,
    __last: *mut *mut unique_ptr_DelayedEventBase,
) -> pair_b409 {
    pair_b409::new_4053(__unwrap_iter_d0e3(__first), __unwrap_iter_d0e3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f111(
    __first: *mut unique_ptr_CompilationEventCallback,
    __last: *mut unique_ptr_CompilationEventCallback,
) -> pair_8ea5 {
    pair_8ea5::new_9803(__unwrap_iter_bb07(__first), __unwrap_iter_bb07(__last))
}

#[inline]
pub unsafe fn __unwrap_range_afe4(
    __first: *mut *mut unique_ptr_V8ConsoleMessage,
    __last: *mut *mut unique_ptr_V8ConsoleMessage,
) -> pair_3eb8 {
    pair_3eb8::new_ac79(__unwrap_iter_b8ed(__first), __unwrap_iter_b8ed(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c5c8(
    __first: *mut unique_ptr_Inspectable,
    __last: *mut unique_ptr_Inspectable,
) -> pair_c89c {
    pair_c89c::new_fee4(__unwrap_iter_4c14(__first), __unwrap_iter_4c14(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2330(
    __first: *mut variant_HistogramUpdate_4b84,
    __last: *mut variant_HistogramUpdate_4b84,
) -> pair_923c {
    pair_923c::new_0246(__unwrap_iter_d4d9(__first), __unwrap_iter_d4d9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a584(
    __first: *mut *mut vector_DeserializationUnit,
    __last: *mut *mut vector_DeserializationUnit,
) -> pair_248b {
    pair_248b::new_b252(__unwrap_iter_7ba2(__first), __unwrap_iter_7ba2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_u8_ptr_u8_ptr(__first: *mut u8, __last: *mut u8) -> pair_u8_ptr_u8_ptr {
    pair_u8_ptr_u8_ptr::new_u8_ptr_u8_ptr_0(__unwrap_iter_u8_ptr_6b9a(__first), __unwrap_iter_u8_ptr_6b9a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_u32_ptr_u32_ptr(__first: *mut u32, __last: *mut u32) -> pair_u32_ptr_u32_ptr {
    pair_u32_ptr_u32_ptr::new_u32_ptr_u32_ptr_0(__unwrap_iter_u32_ptr_9efb(__first), __unwrap_iter_u32_ptr_9efb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_usize_ptr_ptr_usize_ptr_ptr(
    __first: *mut *mut usize,
    __last: *mut *mut usize,
) -> pair_usize_ptr_ptr_usize_ptr_ptr {
    pair_usize_ptr_ptr_usize_ptr_ptr::new_usize_ptr_ptr_usize_ptr_ptr_0(
        __unwrap_iter_usize_ptr_ptr_112e(__first),
        __unwrap_iter_usize_ptr_ptr_112e(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_usize_ptr_usize_ptr(__first: *mut usize, __last: *mut usize) -> pair_usize_ptr_usize_ptr {
    pair_usize_ptr_usize_ptr::new_usize_ptr_usize_ptr_0(
        __unwrap_iter_usize_ptr_4586(__first),
        __unwrap_iter_usize_ptr_4586(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_f84f6(
    __first: *mut *mut AllocationProfile_Node,
    __last: *mut *mut AllocationProfile_Node,
) -> __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_fb9f6 {
    __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_fb9f6::new_Node_ptr_ptr_Node_ptr_ptr_0(
        __unwrap_iter_Node_ptr_ptr_eb0f(__first),
        __unwrap_iter_Node_ptr_ptr_eb0f(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_e1c0(__first: *mut CpuProfileDeoptFrame, __last: *mut CpuProfileDeoptFrame) -> pair_a306 {
    pair_a306::new_465d(__unwrap_iter_0376(__first), __unwrap_iter_0376(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f725(
    __first: *mut Isolate_UseCounterFeature,
    __last: *mut Isolate_UseCounterFeature,
) -> pair_0441 {
    pair_0441::new_ad0e(__unwrap_iter_86de(__first), __unwrap_iter_86de(__last))
}

#[inline]
pub unsafe fn __unwrap_range_MemoryRange_ptr_MemoryRange_ptr(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
) -> pair_MemoryRange_ptr_MemoryRange_ptr {
    pair_MemoryRange_ptr_MemoryRange_ptr::new_MemoryRange_ptr_2d2c(
        __unwrap_iter_MemoryRange_ptr_d051(__first),
        __unwrap_iter_MemoryRange_ptr_d051(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_707d(__first: *mut AddressRegion, __last: *mut AddressRegion) -> pair_dfd1 {
    pair_dfd1::new_0fd0(__unwrap_iter_eeaa(__first), __unwrap_iter_eeaa(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6250(__first: *mut Vector_const_u8, __last: *mut Vector_const_u8) -> pair_b4db {
    pair_b4db::new_ad42(__unwrap_iter_b3ed(__first), __unwrap_iter_b3ed(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5d60(
    __first: *mut AllocationCounter_AllocationObserverCounter,
    __last: *mut AllocationCounter_AllocationObserverCounter,
) -> pair_5f2f {
    pair_5f2f::new_dc85(__unwrap_iter_0c4d(__first), __unwrap_iter_0c4d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Cluster_ptr_ptr_Cluster_ptr_ptr(
    __first: *mut *mut Cluster,
    __last: *mut *mut Cluster,
) -> pair_Cluster_ptr_ptr_Cluster_ptr_ptr {
    pair_Cluster_ptr_ptr_Cluster_ptr_ptr::new_Cluster_ptr_ptr_4cfe(
        __unwrap_iter_Cluster_ptr_ptr_0ac9(__first),
        __unwrap_iter_Cluster_ptr_ptr_0ac9(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2b37(__first: *mut ContinuationRecord, __last: *mut ContinuationRecord) -> pair_1707 {
    pair_1707::new_bb65(__unwrap_iter_8229(__first), __unwrap_iter_8229(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f15b(
    __first: *mut *mut CpuProfile_SampleInfo,
    __last: *mut *mut CpuProfile_SampleInfo,
) -> pair_a807 {
    pair_a807::new_c6d3(__unwrap_iter_c79b(__first), __unwrap_iter_c79b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b1e5(
    __first: *mut *mut DeoptimizationLiteral,
    __last: *mut *mut DeoptimizationLiteral,
) -> pair_74c6 {
    pair_74c6::new_515c(__unwrap_iter_f3ea(__first), __unwrap_iter_f3ea(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Flag_ptr_Flag_ptr(__first: *mut Flag, __last: *mut Flag) -> pair_Flag_ptr_Flag_ptr {
    pair_Flag_ptr_Flag_ptr::new_Flag_ptr_Flag_ptr_0(
        __unwrap_iter_Flag_ptr_a122(__first),
        __unwrap_iter_Flag_ptr_a122(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_FrameSummary_ptr_b2d8(
    __first: *mut FrameSummary,
    __last: *mut FrameSummary,
) -> pair_FrameSummary_ptr_c1f8 {
    pair_FrameSummary_ptr_c1f8::new_FrameSummary_ptr_f7ab(
        __unwrap_iter_FrameSummary_ptr_658b(__first),
        __unwrap_iter_FrameSummary_ptr_658b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_a6a1(
    __first: *mut *mut Handle_InState_SourceTextModule_5_6,
    __last: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> pair_8525 {
    pair_8525::new_b395(__unwrap_iter_4fe8(__first), __unwrap_iter_4fe8(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f340(
    __first: *mut *mut Handle_TrustedObject,
    __last: *mut *mut Handle_TrustedObject,
) -> pair_c4e9 {
    pair_c4e9::new_d390(__unwrap_iter_843f(__first), __unwrap_iter_843f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_489f(__first: *mut *mut HeapEntry, __last: *mut *mut HeapEntry) -> pair_560e {
    pair_560e::new_559c(__unwrap_iter_4575(__first), __unwrap_iter_4575(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b8d0(__first: *mut *mut HeapGraphEdge, __last: *mut *mut HeapGraphEdge) -> pair_f82c {
    pair_f82c::new_8430(__unwrap_iter_b1ca(__first), __unwrap_iter_b1ca(__last))
}

#[inline]
pub unsafe fn __unwrap_range_be71(
    __first: *mut *mut HeapObjectAllocationTracker,
    __last: *mut *mut HeapObjectAllocationTracker,
) -> pair_c9f4 {
    pair_c9f4::new_8052(__unwrap_iter_4cb0(__first), __unwrap_iter_4cb0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_EntryInfo_ptr_EntryInfo_ptr(
    __first: *mut HeapObjectsMap_EntryInfo,
    __last: *mut HeapObjectsMap_EntryInfo,
) -> pair_EntryInfo_ptr_EntryInfo_ptr {
    pair_EntryInfo_ptr_EntryInfo_ptr::new_EntryInfo_ptr_EntryInfo_ptr_0(
        __unwrap_iter_EntryInfo_ptr_4ca0(__first),
        __unwrap_iter_EntryInfo_ptr_4ca0(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_8481(__first: *mut *mut LargePage, __last: *mut *mut LargePage) -> pair_9009 {
    pair_9009::new_0805(__unwrap_iter_e98c(__first), __unwrap_iter_e98c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Job_ptr_ptr_Job_ptr_ptr(
    __first: *mut *mut LazyCompileDispatcher_Job,
    __last: *mut *mut LazyCompileDispatcher_Job,
) -> pair_Job_ptr_ptr_Job_ptr_ptr {
    pair_Job_ptr_ptr_Job_ptr_ptr::new_Job_ptr_ptr_Job_ptr_ptr_0(
        __unwrap_iter_Job_ptr_ptr_a65d(__first),
        __unwrap_iter_Job_ptr_ptr_a65d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_4d99(
    __first: *mut *mut LogEventListener,
    __last: *mut *mut LogEventListener,
) -> pair_4d46 {
    pair_4d46::new_a73f(__unwrap_iter_4699(__first), __unwrap_iter_4699(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1721(
    __first: *mut MachineRepresentation,
    __last: *mut MachineRepresentation,
) -> pair_7cac {
    pair_7cac::new_c16b(__unwrap_iter_6166(__first), __unwrap_iter_6166(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7324(
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
) -> pair_d7e9 {
    pair_d7e9::new_2423(__unwrap_iter_457d(__first), __unwrap_iter_457d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4c99(__first: *mut *mut MutablePage, __last: *mut *mut MutablePage) -> pair_ba0b {
    pair_ba0b::new_b2c8(__unwrap_iter_39e3(__first), __unwrap_iter_39e3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4241(__first: *const *mut MutablePage, __last: *const *mut MutablePage) -> pair_eff2 {
    pair_eff2::new_b20e(__unwrap_iter_2a84(__first), __unwrap_iter_2a84(__last))
}

#[inline]
pub unsafe fn __unwrap_range_52d2(__first: *mut *mut NormalPage, __last: *mut *mut NormalPage) -> pair_147c {
    pair_147c::new_d094(__unwrap_iter_ca67(__first), __unwrap_iter_ca67(__last))
}

#[inline]
pub unsafe fn __unwrap_range_PooledPage_ptr_PooledPage_ptr(
    __first: *mut PooledPage,
    __last: *mut PooledPage,
) -> pair_PooledPage_ptr_PooledPage_ptr {
    pair_PooledPage_ptr_PooledPage_ptr::new_PooledPage_ptr_PooledPage_ptr_0(
        __unwrap_iter_PooledPage_ptr_956f(__first),
        __unwrap_iter_PooledPage_ptr_956f(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_21a8(__first: *const *mut ReadOnlyPage, __last: *const *mut ReadOnlyPage) -> pair_5c0a {
    pair_5c0a::new_42fe(__unwrap_iter_148f(__first), __unwrap_iter_148f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b166(
    __first: *mut *mut SafepointTableBuilder_CompressedEntry,
    __last: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> pair_c436 {
    pair_c436::new_5af3(__unwrap_iter_0234(__first), __unwrap_iter_0234(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4d6c(__first: *mut Tagged_Context, __last: *mut Tagged_Context) -> pair_a7af {
    pair_a7af::new_8285(__unwrap_iter_b65f(__first), __unwrap_iter_b65f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8c00(__first: *mut Tagged_HeapObject, __last: *mut Tagged_HeapObject) -> pair_174c {
    pair_174c::new_d81c(__unwrap_iter_7141(__first), __unwrap_iter_7141(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2530(__first: *mut Tagged_NativeContext, __last: *mut Tagged_NativeContext) -> pair_31e5 {
    pair_31e5::new_08b8(__unwrap_iter_8306(__first), __unwrap_iter_8306(__last))
}

#[inline]
pub unsafe fn __unwrap_range_127b(
    __first: *mut *mut *mut TurbofanCompilationJob,
    __last: *mut *mut *mut TurbofanCompilationJob,
) -> pair_896c {
    pair_896c::new_7a23(__unwrap_iter_f2e4(__first), __unwrap_iter_f2e4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7494(
    __first: *mut *mut TurbofanCompilationJob,
    __last: *mut *mut TurbofanCompilationJob,
) -> pair_62fe {
    pair_62fe::new_73ae(__unwrap_iter_125a(__first), __unwrap_iter_125a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Zone_ptr_ptr_Zone_ptr_ptr(
    __first: *mut *mut Zone,
    __last: *mut *mut Zone,
) -> pair_Zone_ptr_ptr_Zone_ptr_ptr {
    pair_Zone_ptr_ptr_Zone_ptr_ptr::new_Zone_ptr_ptr_Zone_ptr_ptr_0(
        __unwrap_iter_Zone_ptr_ptr_3fcb(__first),
        __unwrap_iter_Zone_ptr_ptr_3fcb(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_3d90(__first: *mut *mut *mut BasicBlock, __last: *mut *mut *mut BasicBlock) -> pair_9158 {
    pair_9158::new_e550(__unwrap_iter_c747(__first), __unwrap_iter_c747(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2c37(
    __first: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __last: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> pair_3e5f {
    pair_3e5f::new_fc47(__unwrap_iter_f193(__first), __unwrap_iter_f193(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e6cc(
    __first: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __last: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> pair_098f {
    pair_098f::new_c02a(__unwrap_iter_f776(__first), __unwrap_iter_f776(__last))
}

#[inline]
pub unsafe fn __unwrap_range_af0a(
    __first: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __last: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> pair_f804 {
    pair_f804::new_c97e(__unwrap_iter_6aa8(__first), __unwrap_iter_6aa8(__last))
}

#[inline]
pub unsafe fn __unwrap_range_CaseInfo_ptr_CaseInfo_ptr(
    __first: *mut CaseInfo,
    __last: *mut CaseInfo,
) -> pair_CaseInfo_ptr_CaseInfo_ptr {
    pair_CaseInfo_ptr_CaseInfo_ptr::new_CaseInfo_ptr_CaseInfo_ptr_0(
        __unwrap_iter_CaseInfo_ptr_b7ad(__first),
        __unwrap_iter_CaseInfo_ptr_b7ad(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2fff(
    __first: *mut *mut ControlEquivalence_DFSStackEntry,
    __last: *mut *mut ControlEquivalence_DFSStackEntry,
) -> pair_d3de {
    pair_d3de::new_4ab9(__unwrap_iter_5720(__first), __unwrap_iter_5720(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ed15(
    __first: *mut *mut *mut DeoptimizationExit,
    __last: *mut *mut *mut DeoptimizationExit,
) -> pair_91fe {
    pair_91fe::new_a116(__unwrap_iter_a4e7(__first), __unwrap_iter_a4e7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_39c4(
    __first: *mut *mut EffectGraphReducer_NodeState,
    __last: *mut *mut EffectGraphReducer_NodeState,
) -> pair_ce03 {
    pair_ce03::new_43bf(__unwrap_iter_b33a(__first), __unwrap_iter_b33a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_02d8(
    __first: *mut *mut GraphReducer_NodeState,
    __last: *mut *mut GraphReducer_NodeState,
) -> pair_8462 {
    pair_8462::new_5413(__unwrap_iter_cf9e(__first), __unwrap_iter_cf9e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_89c8(__first: *mut *mut Instruction, __last: *mut *mut Instruction) -> pair_d6e0 {
    pair_d6e0::new_283f(__unwrap_iter_e3b7(__first), __unwrap_iter_e3b7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d65d(
    __first: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __last: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> pair_d80f {
    pair_d80f::new_bea2(__unwrap_iter_a005(__first), __unwrap_iter_a005(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1e31(__first: *mut *mut MoveOperands, __last: *mut *mut MoveOperands) -> pair_15d0 {
    pair_15d0::new_aa68(__unwrap_iter_bfab(__first), __unwrap_iter_bfab(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Node_ptr_ptr_ptr_0df0(
    __first: *mut *mut *mut Node,
    __last: *mut *mut *mut Node,
) -> pair_Node_ptr_ptr_ptr_865b {
    pair_Node_ptr_ptr_ptr_865b::new_Node_ptr_ptr_ptr_4110(
        __unwrap_iter_Node_ptr_ptr_ptr_77ad(__first),
        __unwrap_iter_Node_ptr_ptr_ptr_77ad(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_d58ed(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
) -> __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_b3f8b {
    __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_b3f8b::new_Node_ptr_ptr_Node_ptr_ptr_0(
        __unwrap_iter_Node_ptr_ptr_d11b(__first),
        __unwrap_iter_Node_ptr_ptr_d11b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_9129(__first: *const *mut Node, __last: *const *mut Node) -> pair_e6dd {
    pair_e6dd::new_8a8a(__unwrap_iter_27ee(__first), __unwrap_iter_27ee(__last))
}

#[inline]
pub unsafe fn __unwrap_range_da21(__first: *mut *mut ObjectData, __last: *mut *mut ObjectData) -> pair_0ca2 {
    pair_0ca2::new_2efe(__unwrap_iter_efe4(__first), __unwrap_iter_efe4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a060(
    __first: *mut *mut RepresentationSelector_NodeState,
    __last: *mut *mut RepresentationSelector_NodeState,
) -> pair_5191 {
    pair_5191::new_5262(__unwrap_iter_873e(__first), __unwrap_iter_873e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6f24(__first: *mut *mut RpoNumber, __last: *mut *mut RpoNumber) -> pair_f05e {
    pair_f05e::new_ee72(__unwrap_iter_e8c5(__first), __unwrap_iter_e8c5(__last))
}

#[inline]
pub unsafe fn __unwrap_range_UseInterval_ptr_UseInterval_ptr(
    __first: *mut UseInterval,
    __last: *mut UseInterval,
) -> pair_UseInterval_ptr_UseInterval_ptr {
    pair_UseInterval_ptr_UseInterval_ptr::new_UseInterval_ptr_404c(
        __unwrap_iter_UseInterval_ptr_d58f(__first),
        __unwrap_iter_UseInterval_ptr_d58f(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_e9bc(__first: *mut *mut UsePosition, __last: *mut *mut UsePosition) -> pair_bd6d {
    pair_bd6d::new_40b6(__unwrap_iter_aae9(__first), __unwrap_iter_aae9(__last))
}

#[inline]
pub unsafe fn __Cr___unwrap_range_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_35_a8469(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
) -> __Cr_pair_Block_ptr_ptr_Block_ptr_ptr_13cd0 {
    __Cr_pair_Block_ptr_ptr_Block_ptr_ptr_13cd0::new_Block_ptr_ptr_Block_ptr_ptr_0(
        __unwrap_iter_Block_ptr_ptr_dfdc(__first),
        __unwrap_iter_Block_ptr_ptr_dfdc(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_OpIndex_ptr_ptr_OpIndex_ptr_ptr(
    __first: *mut *mut OpIndex,
    __last: *mut *mut OpIndex,
) -> pair_OpIndex_ptr_ptr_OpIndex_ptr_ptr {
    pair_OpIndex_ptr_ptr_OpIndex_ptr_ptr::new_OpIndex_ptr_ptr_6572(
        __unwrap_iter_OpIndex_ptr_ptr_7e96(__first),
        __unwrap_iter_OpIndex_ptr_ptr_7e96(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_OpIndex_ptr_OpIndex_ptr(
    __first: *mut OpIndex,
    __last: *mut OpIndex,
) -> pair_OpIndex_ptr_OpIndex_ptr {
    pair_OpIndex_ptr_OpIndex_ptr::new_OpIndex_ptr_OpIndex_ptr_0(
        __unwrap_iter_OpIndex_ptr_1faf(__first),
        __unwrap_iter_OpIndex_ptr_1faf(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_3036(
    __first: *mut *mut SnapshotTable_bool_SnapshotData,
    __last: *mut *mut SnapshotTable_bool_SnapshotData,
) -> pair_5c1a {
    pair_5c1a::new_cb4d(__unwrap_iter_300e(__first), __unwrap_iter_300e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e427(
    __first: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> pair_b1d7 {
    pair_b1d7::new_b4de(__unwrap_iter_4ec7(__first), __unwrap_iter_4ec7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1164(
    __first: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __last: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> pair_b228 {
    pair_b228::new_f421(__unwrap_iter_7a72(__first), __unwrap_iter_7a72(__last))
}

#[inline]
pub unsafe fn __unwrap_range_adf8(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> pair_97fe {
    pair_97fe::new_7e69(__unwrap_iter_34ba(__first), __unwrap_iter_34ba(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6f54(
    __first: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __last: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> pair_af27 {
    pair_af27::new_810b(__unwrap_iter_83f9(__first), __unwrap_iter_83f9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_024a(
    __first: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __last: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> pair_84be {
    pair_84be::new_dcd2(__unwrap_iter_850b(__first), __unwrap_iter_850b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6136(
    __first: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __last: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> pair_8727 {
    pair_8727::new_8fea(__unwrap_iter_c23c(__first), __unwrap_iter_c23c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2254(
    __first: *mut *mut SnapshotTable_Type_SnapshotData,
    __last: *mut *mut SnapshotTable_Type_SnapshotData,
) -> pair_59fb {
    pair_59fb::new_c077(__unwrap_iter_0cd1(__first), __unwrap_iter_0cd1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_197b(
    __first: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> pair_5c78 {
    pair_5c78::new_1510(__unwrap_iter_2631(__first), __unwrap_iter_2631(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a750(
    __first: *mut *mut FieldValuesTable_SnapshotData,
    __last: *mut *mut FieldValuesTable_SnapshotData,
) -> pair_4478 {
    pair_4478::new_ccae(__unwrap_iter_bcef(__first), __unwrap_iter_bcef(__last))
}

#[inline]
pub unsafe fn __unwrap_range_bfde(
    __first: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __last: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> pair_23df {
    pair_23df::new_e7c1(__unwrap_iter_76c6(__first), __unwrap_iter_76c6(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e272(
    __first: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> pair_3d8e {
    pair_3d8e::new_df88(__unwrap_iter_45d7(__first), __unwrap_iter_45d7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4e28(
    __first: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> pair_d16d {
    pair_d16d::new_a98d(__unwrap_iter_9dac(__first), __unwrap_iter_9dac(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f140(
    __first: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> pair_2232 {
    pair_2232::new_295e(__unwrap_iter_e1bf(__first), __unwrap_iter_e1bf(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cb2c(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> pair_434f {
    pair_434f::new_fefd(__unwrap_iter_a4a4(__first), __unwrap_iter_a4a4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_76eb(
    __first: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __last: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> pair_2a27 {
    pair_2a27::new_7a3d(__unwrap_iter_bc6a(__first), __unwrap_iter_bc6a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fd52(
    __first: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __last: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> pair_3f81 {
    pair_3f81::new_6da5(__unwrap_iter_c075(__first), __unwrap_iter_c075(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7167(
    __first: *mut *mut SnapshotTableEntry_9c35,
    __last: *mut *mut SnapshotTableEntry_9c35,
) -> pair_4284 {
    pair_4284::new_233b(__unwrap_iter_d129(__first), __unwrap_iter_d129(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9a02(
    __first: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> pair_6605 {
    pair_6605::new_7025(__unwrap_iter_613b(__first), __unwrap_iter_613b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a26f(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> pair_31f5 {
    pair_31f5::new_1481(__unwrap_iter_2525(__first), __unwrap_iter_2525(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9bd6(
    __first: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __last: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> pair_1f5d {
    pair_1f5d::new_fb39(__unwrap_iter_3abf(__first), __unwrap_iter_3abf(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a62d(
    __first: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __last: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> pair_0b65 {
    pair_0b65::new_ab79(__unwrap_iter_e815(__first), __unwrap_iter_e815(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Case_ptr_Case_ptr(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
) -> pair_Case_ptr_Case_ptr {
    pair_Case_ptr_Case_ptr::new_Case_ptr_Case_ptr_0(
        __unwrap_iter_Case_ptr_7676(__first),
        __unwrap_iter_Case_ptr_7676(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_V_Object_ptr_V_Object_ptr(
    __first: *mut V_Object,
    __last: *mut V_Object,
) -> pair_V_Object_ptr_V_Object_ptr {
    pair_V_Object_ptr_V_Object_ptr::new_V_Object_ptr_V_Object_ptr_0(
        __unwrap_iter_V_Object_ptr_0459(__first),
        __unwrap_iter_V_Object_ptr_0459(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_c8d0(
    __first: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __last: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> pair_085e {
    pair_085e::new_79e3(__unwrap_iter_1bc1(__first), __unwrap_iter_1bc1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5c48(
    __first: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __last: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> pair_5f63 {
    pair_5f63::new_37c2(__unwrap_iter_d490(__first), __unwrap_iter_d490(__last))
}

#[inline]
pub unsafe fn __unwrap_range_65f5(
    __first: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __last: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> __Cr_pair_0a1b_f0a1b {
    __Cr_pair_0a1b_f0a1b::new_7215(__unwrap_iter_4acb(__first), __unwrap_iter_4acb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_cd51(
    __first: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __last: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> pair_613f {
    pair_613f::new_bff9(__unwrap_iter_7c5c(__first), __unwrap_iter_7c5c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3b56(
    __first: *mut *mut *mut LoopEffects,
    __last: *mut *mut *mut LoopEffects,
) -> pair_6ee3 {
    pair_6ee3::new_b5c3(__unwrap_iter_efc1(__first), __unwrap_iter_efc1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e57f(
    __first: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __last: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> pair_2542 {
    pair_2542::new_5ab9(__unwrap_iter_e2f9(__first), __unwrap_iter_e2f9(__last))
}

#[inline]
pub unsafe fn __Cr___unwrap_range_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_35_0c89b(
    __first: *mut *mut crate::src::maglev::maglev_ir::Node,
    __last: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_1458c {
    __Cr_pair_Node_ptr_ptr_Node_ptr_ptr_1458c::new_Node_ptr_ptr_Node_ptr_ptr_0(
        __unwrap_iter_Node_ptr_ptr_785f(__first),
        __unwrap_iter_Node_ptr_ptr_785f(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_0a37(
    __first: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __last: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> pair_7f69 {
    pair_7f69::new_2185(__unwrap_iter_1ede(__first), __unwrap_iter_1ede(__last))
}

#[inline]
pub unsafe fn __unwrap_range_99de(
    __first: *const *mut SubgraphBase_3fd1_Variable,
    __last: *const *mut SubgraphBase_3fd1_Variable,
) -> pair_34f2 {
    pair_34f2::new_d7d8(__unwrap_iter_91ff(__first), __unwrap_iter_91ff(__last))
}

#[inline]
pub unsafe fn __unwrap_range_46cb(__first: *mut *mut ValueNode, __last: *mut *mut ValueNode) -> pair_4c3d {
    pair_4c3d::new_8605(__unwrap_iter_84bc(__first), __unwrap_iter_84bc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Interval_ptr_Interval_ptr(
    __first: *mut Interval,
    __last: *mut Interval,
) -> pair_Interval_ptr_Interval_ptr {
    pair_Interval_ptr_Interval_ptr::new_Interval_ptr_Interval_ptr_0(
        __unwrap_iter_Interval_ptr_c99d(__first),
        __unwrap_iter_Interval_ptr_c99d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Tree_ptr_ptr_Tree_ptr_ptr(
    __first: *mut *mut Tree,
    __last: *mut *mut Tree,
) -> pair_Tree_ptr_ptr_Tree_ptr_ptr {
    pair_Tree_ptr_ptr_Tree_ptr_ptr::new_Tree_ptr_ptr_Tree_ptr_ptr_0(
        __unwrap_iter_Tree_ptr_ptr_9357(__first),
        __unwrap_iter_Tree_ptr_ptr_9357(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_03e6(__first: *mut WeakScriptHandle, __last: *mut WeakScriptHandle) -> pair_ed52 {
    pair_ed52::new_368e(__unwrap_iter_9b92(__first), __unwrap_iter_9b92(__last))
}

#[inline]
pub unsafe fn __unwrap_range_CallTarget_ptr_CallTarget_ptr(
    __first: *mut CallTarget,
    __last: *mut CallTarget,
) -> pair_CallTarget_ptr_CallTarget_ptr {
    pair_CallTarget_ptr_CallTarget_ptr::new_CallTarget_ptr_CallTarget_ptr_0(
        __unwrap_iter_CallTarget_ptr_911a(__first),
        __unwrap_iter_CallTarget_ptr_911a(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_e4f5(
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
) -> pair_3a50 {
    pair_3a50::new_8b45(__unwrap_iter_7d40(__first), __unwrap_iter_7d40(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Value_ptr_Value_ptr(
    __first: *mut DebugSideTable_Entry_Value,
    __last: *mut DebugSideTable_Entry_Value,
) -> pair_Value_ptr_Value_ptr {
    pair_Value_ptr_Value_ptr::new_Value_ptr_Value_ptr_0(
        __unwrap_iter_Value_ptr_a5dc(__first),
        __unwrap_iter_Value_ptr_a5dc(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_8d28(__first: *mut DeserializationUnit, __last: *mut DeserializationUnit) -> pair_ad34 {
    pair_ad34::new_c8ec(__unwrap_iter_385b(__first), __unwrap_iter_385b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6f35(__first: *mut LiftoffVarState, __last: *mut LiftoffVarState) -> pair_7cbd {
    pair_7cbd::new_409a(__unwrap_iter_0fde(__first), __unwrap_iter_0fde(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fd51(__first: *mut UnpublishedWasmCode, __last: *mut UnpublishedWasmCode) -> pair_cab7 {
    pair_cab7::new_cb1d(__unwrap_iter_947a(__first), __unwrap_iter_947a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ValueType_ptr_ValueType_ptr(
    __first: *mut ValueType,
    __last: *mut ValueType,
) -> pair_ValueType_ptr_ValueType_ptr {
    pair_ValueType_ptr_ValueType_ptr::new_ValueType_ptr_ValueType_ptr_0(
        __unwrap_iter_ValueType_ptr_e31a(__first),
        __unwrap_iter_ValueType_ptr_e31a(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_WasmCode_ptr_ptr_11f0(
    __first: *mut *mut WasmCode,
    __last: *mut *mut WasmCode,
) -> pair_WasmCode_ptr_ptr_5553 {
    pair_WasmCode_ptr_ptr_5553::new_WasmCode_ptr_ptr_fc36(
        __unwrap_iter_WasmCode_ptr_ptr_5870(__first),
        __unwrap_iter_WasmCode_ptr_ptr_5870(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_89bd(__first: *mut WasmCompilationUnit, __last: *mut WasmCompilationUnit) -> pair_c495 {
    pair_c495::new_e8d3(__unwrap_iter_8bec(__first), __unwrap_iter_8bec(__last))
}

#[inline]
pub unsafe fn __unwrap_range_WasmExport_ptr_WasmExport_ptr(
    __first: *mut WasmExport,
    __last: *mut WasmExport,
) -> pair_WasmExport_ptr_WasmExport_ptr {
    pair_WasmExport_ptr_WasmExport_ptr::new_WasmExport_ptr_WasmExport_ptr_0(
        __unwrap_iter_WasmExport_ptr_a633(__first),
        __unwrap_iter_WasmExport_ptr_a633(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Sampler_ptr_ptr_Sampler_ptr_ptr(
    __first: *mut *mut Sampler,
    __last: *mut *mut Sampler,
) -> pair_Sampler_ptr_ptr_Sampler_ptr_ptr {
    pair_Sampler_ptr_ptr_Sampler_ptr_ptr::new_Sampler_ptr_ptr_9856(
        __unwrap_iter_Sampler_ptr_ptr_ff1a(__first),
        __unwrap_iter_Sampler_ptr_ptr_ff1a(__last),
    )
}

#[inline]
pub unsafe fn __Cr___unwrap_range_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_State_ptr_ptr_35_0fcc7(
    __first: *mut *mut State,
    __last: *mut *mut State,
) -> __Cr_pair_State_ptr_ptr_State_ptr_ptr_cfd0e {
    __Cr_pair_State_ptr_ptr_State_ptr_ptr_cfd0e::new_State_ptr_ptr_State_ptr_ptr_0(
        __unwrap_iter_State_ptr_ptr_7886(__first),
        __unwrap_iter_State_ptr_ptr_7886(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_String16_ptr_String16_ptr(
    __first: *mut String16,
    __last: *mut String16,
) -> pair_String16_ptr_String16_ptr {
    pair_String16_ptr_String16_ptr::new_String16_ptr_String16_ptr_0(
        __unwrap_iter_String16_ptr_dce5(__first),
        __unwrap_iter_String16_ptr_dce5(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2c65(
    __first: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __last: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> pair_36a9 {
    pair_36a9::new_c8fe(__unwrap_iter_749a(__first), __unwrap_iter_749a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f7b9(
    __first: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __last: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> pair_bc78 {
    pair_bc78::new_d921(__unwrap_iter_6e44(__first), __unwrap_iter_6e44(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9af9(
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> pair_826e {
    pair_826e::new_3a38(__unwrap_iter_1e97(__first), __unwrap_iter_1e97(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fn_ptr_fn_ptr(
    __first: *mut Option<unsafe fn(*mut Isolate)>,
    __last: *mut Option<unsafe fn(*mut Isolate)>,
) -> pair_fn_ptr_fn_ptr {
    pair_fn_ptr_fn_ptr::new_fn_ptr_fn_ptr_0(__unwrap_iter_fn_ptr_7af0(__first), __unwrap_iter_fn_ptr_7af0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_fn_ptr_const_fn_ptr(
    __first: *const Option<unsafe fn(*mut Isolate)>,
    __last: *const Option<unsafe fn(*mut Isolate)>,
) -> pair_const_fn_ptr_const_fn_ptr {
    pair_const_fn_ptr_const_fn_ptr::new_const_fn_ptr_const_fn_ptr_0(
        __unwrap_iter_const_fn_ptr_e596(__first),
        __unwrap_iter_const_fn_ptr_e596(__last),
    )
}

#[inline]
pub unsafe fn __rewrap_range_State_ptr_ptr_f999(
    __orig_iter: *mut *mut Formatter_State,
    __iter: *mut *mut Formatter_State,
) -> *mut *mut Formatter_State {
    __rewrap_iter_State_ptr_ptr_9c8e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_u16_ptr_u16_ptr_u16_ptr(__orig_iter: *mut u16, __iter: *mut u16) -> *mut u16 {
    __rewrap_iter_u16_ptr_u16_ptr_6fdb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_i8_ptr_ptr_66e7(
    __orig_iter: *const *const i8,
    __iter: *const *const i8,
) -> *const *const i8 {
    __rewrap_iter_const_i8_ptr_ptr_d9b2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_u16_ptr_de6c(__orig_iter: *const u16, __iter: *const u16) -> *const u16 {
    __rewrap_iter_const_u16_ptr_c3d0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_f64_ptr_e33e(__orig_iter: *const f64, __iter: *const f64) -> *const f64 {
    __rewrap_iter_const_f64_ptr_8d56(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_f32_ptr_517d(__orig_iter: *const f32, __iter: *const f32) -> *const f32 {
    __rewrap_iter_const_f32_ptr_1a61(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_i32_ptr_9f48(__orig_iter: *const i32, __iter: *const i32) -> *const i32 {
    __rewrap_iter_const_i32_ptr_cfad(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6954(__orig_iter: *const csub_match, __iter: *const csub_match) -> *const csub_match {
    __rewrap_iter_9dd5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a15f(
    __orig_iter: *const pair_i32_i32,
    __iter: *const pair_i32_i32,
) -> *const pair_i32_i32 {
    __rewrap_iter_8cf0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3821(
    __orig_iter: *const pair_usize_const_i8_ptr,
    __iter: *const pair_usize_const_i8_ptr,
) -> *const pair_usize_const_i8_ptr {
    __rewrap_iter_a5a7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_string_ptr_89a3(__orig_iter: *const string, __iter: *const string) -> *const string {
    __rewrap_iter_const_string_ptr_edd8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3a3f(__orig_iter: *const vector_u8, __iter: *const vector_u8) -> *const vector_u8 {
    __rewrap_iter_1b6a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_u8_ptr_5ee3(__orig_iter: *const u8, __iter: *const u8) -> *const u8 {
    __rewrap_iter_const_u8_ptr_6cd8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_u32_ptr_0b3e(__orig_iter: *const u32, __iter: *const u32) -> *const u32 {
    __rewrap_iter_const_u32_ptr_e1e3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_usize_ptr_e00c(__orig_iter: *const usize, __iter: *const usize) -> *const usize {
    __rewrap_iter_const_usize_ptr_d9dc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_u16_ptr_cc02(__orig_iter: *const u16, __iter: *const u16) -> *const u16 {
    __rewrap_iter_const_u16_ptr_2679(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3bc3(
    __orig_iter: *const AllocationProfile_Allocation,
    __iter: *const AllocationProfile_Allocation,
) -> *const AllocationProfile_Allocation {
    __rewrap_iter_2108(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_Sample_ptr_288b(
    __orig_iter: *const AllocationProfile_Sample,
    __iter: *const AllocationProfile_Sample,
) -> *const AllocationProfile_Sample {
    __rewrap_iter_const_Sample_ptr_1dbf(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6e29(
    __orig_iter: *const CpuProfileDeoptFrame,
    __iter: *const CpuProfileDeoptFrame,
) -> *const CpuProfileDeoptFrame {
    __rewrap_iter_585f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c59b(
    __orig_iter: *const Isolate_UseCounterFeature,
    __iter: *const Isolate_UseCounterFeature,
) -> *const Isolate_UseCounterFeature {
    __rewrap_iter_275f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5822(
    __orig_iter: *const DiscriminatedUnion_f0d8,
    __iter: *const DiscriminatedUnion_f0d8,
) -> *const DiscriminatedUnion_f0d8 {
    __rewrap_iter_1c6c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d8d6(
    __orig_iter: *const CodeEntryAndPosition,
    __iter: *const CodeEntryAndPosition,
) -> *const CodeEntryAndPosition {
    __rewrap_iter_af7d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_cfea(
    __orig_iter: *const CoverageBlock,
    __iter: *const CoverageBlock,
) -> *const CoverageBlock {
    __rewrap_iter_f127(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_aef2(
    __orig_iter: *const DirectHandleUnchecked_JSMessageObject,
    __iter: *const DirectHandleUnchecked_JSMessageObject,
) -> *const DirectHandleUnchecked_JSMessageObject {
    __rewrap_iter_f0f9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4780(
    __orig_iter: *const DirectHandleUnchecked_SourceTextModule,
    __iter: *const DirectHandleUnchecked_SourceTextModule,
) -> *const DirectHandleUnchecked_SourceTextModule {
    __rewrap_iter_617a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_cb2a(
    __orig_iter: *const LocalUnchecked_Message,
    __iter: *const LocalUnchecked_Message,
) -> *const LocalUnchecked_Message {
    __rewrap_iter_aeb6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0a24(
    __orig_iter: *const LocalUnchecked_Module,
    __iter: *const LocalUnchecked_Module,
) -> *const LocalUnchecked_Module {
    __rewrap_iter_c62b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_dbe7(
    __orig_iter: *const MachineRepresentation,
    __iter: *const MachineRepresentation,
) -> *const MachineRepresentation {
    __rewrap_iter_7519(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_324e(__orig_iter: *const MachineType, __iter: *const MachineType) -> *const MachineType {
    __rewrap_iter_b14e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a78c(
    __orig_iter: *const PinnedObjectEntry,
    __iter: *const PinnedObjectEntry,
) -> *const PinnedObjectEntry {
    __rewrap_iter_91ec(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0f68(
    __orig_iter: *const SerializeEmbedderFieldsCallback,
    __iter: *const SerializeEmbedderFieldsCallback,
) -> *const SerializeEmbedderFieldsCallback {
    __rewrap_iter_fb27(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_acd6(
    __orig_iter: *const Tagged_Context,
    __iter: *const Tagged_Context,
) -> *const Tagged_Context {
    __rewrap_iter_023e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f1f0(__orig_iter: *const CaseInfo, __iter: *const CaseInfo) -> *const CaseInfo {
    __rewrap_iter_8888(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_Type_ptr_a100(__orig_iter: *const Type, __iter: *const Type) -> *const Type {
    __rewrap_iter_const_Type_ptr_afb5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Block_ptr_ptr_4bb7(
    __orig_iter: *mut *const Block,
    __iter: *mut *const Block,
) -> *mut *const Block {
    __rewrap_iter_Block_ptr_ptr_1968(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c494(__orig_iter: *const Interval, __iter: *const Interval) -> *const Interval {
    __rewrap_iter_1d28(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_70c5(
    __orig_iter: *const ModuleTypeIndex,
    __iter: *const ModuleTypeIndex,
) -> *const ModuleTypeIndex {
    __rewrap_iter_97b9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e128(__orig_iter: *const ValueKind, __iter: *const ValueKind) -> *const ValueKind {
    __rewrap_iter_3d29(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_539b(__orig_iter: *const ValueType, __iter: *const ValueType) -> *const ValueType {
    __rewrap_iter_651b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9845(__orig_iter: *const WasmExport, __iter: *const WasmExport) -> *const WasmExport {
    __rewrap_iter_d371(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_BasePage_ptr_ptr_afb7(
    __orig_iter: *mut *mut BasePage,
    __iter: *mut *mut BasePage,
) -> *mut *mut BasePage {
    __rewrap_iter_BasePage_ptr_ptr_ff60(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5b46(
    __orig_iter: *mut BasicPersistent_MicrotaskQueue_1c92,
    __iter: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __rewrap_iter_948e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_HeapBase_ptr_ptr_c038(
    __orig_iter: *mut *mut HeapBase,
    __iter: *mut *mut HeapBase,
) -> *mut *mut HeapBase {
    __rewrap_iter_HeapBase_ptr_ptr_6f74(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f219(
    __orig_iter: *mut *mut MoveListener,
    __iter: *mut *mut MoveListener,
) -> *mut *mut MoveListener {
    __rewrap_iter_03cb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_PreFinalizer_ptr_8837(
    __orig_iter: *mut PreFinalizer,
    __iter: *mut PreFinalizer,
) -> *mut PreFinalizer {
    __rewrap_iter_PreFinalizer_ptr_3ee6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4a0f(
    __orig_iter: *mut *mut StatsCollector_AllocationObserver,
    __iter: *mut *mut StatsCollector_AllocationObserver,
) -> *mut *mut StatsCollector_AllocationObserver {
    __rewrap_iter_8743(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e772(
    __orig_iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __iter: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __rewrap_iter_8c35(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f64_ptr_f64_ptr_f64_ptr(__orig_iter: *mut f64, __iter: *mut f64) -> *mut f64 {
    __rewrap_iter_f64_ptr_f64_ptr_3aa2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f32_ptr_f32_ptr_f32_ptr(__orig_iter: *mut f32, __iter: *mut f32) -> *mut f32 {
    __rewrap_iter_f32_ptr_f32_ptr_a995(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_i32_ptr_ptr_6a77(__orig_iter: *mut *mut i32, __iter: *mut *mut i32) -> *mut *mut i32 {
    __rewrap_iter_i32_ptr_ptr_27c3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_i32_ptr_i32_ptr_i32_ptr(__orig_iter: *mut i32, __iter: *mut i32) -> *mut i32 {
    __rewrap_iter_i32_ptr_i32_ptr_1eb3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e1e0(
    __orig_iter: __bit_iterator___bitset_2_128_0,
    __iter: __bit_iterator___bitset_2_128_0,
) -> __bit_iterator___bitset_2_128_0 {
    __rewrap_iter_f80b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d445(
    __orig_iter: __deque_iterator_fe89,
    __iter: __deque_iterator_fe89,
) -> __deque_iterator_fe89 {
    __rewrap_iter_24f8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a805(
    __orig_iter: __deque_iterator_31f5,
    __iter: __deque_iterator_31f5,
) -> __deque_iterator_31f5 {
    __rewrap_iter_f603(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5c23(
    __orig_iter: *mut *mut __state_i8,
    __iter: *mut *mut __state_i8,
) -> *mut *mut __state_i8 {
    __rewrap_iter_99dd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_41d4(
    __orig_iter: __wrap_iter_const_i8_ptr,
    __iter: *const i8,
) -> __wrap_iter_const_i8_ptr {
    __rewrap_iter_63df(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_cb46(
    __orig_iter: __wrap_iter_6549,
    __iter: *const pair_span_const_u8_span_const_u8,
) -> __wrap_iter_6549 {
    __rewrap_iter_1cc6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_baaa(
    __orig_iter: __wrap_iter_const_u8_ptr,
    __iter: *const u8,
) -> __wrap_iter_const_u8_ptr {
    __rewrap_iter_e6d2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1e65(
    __orig_iter: __wrap_iter_769d,
    __iter: *const DiscriminatedUnion_f0d8,
) -> __wrap_iter_769d {
    __rewrap_iter_5907(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6419(
    __orig_iter: __wrap_iter_BasePage_ptr_ptr,
    __iter: *mut *mut BasePage,
) -> __wrap_iter_BasePage_ptr_ptr {
    __rewrap_iter_4c5d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0401(__orig_iter: __wrap_iter_string_ptr, __iter: *mut string) -> __wrap_iter_string_ptr {
    __rewrap_iter_ed81(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c04a(
    __orig_iter: __wrap_iter_545b,
    __iter: *mut variant_HistogramUpdate_4b84,
) -> __wrap_iter_545b {
    __rewrap_iter_5028(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4553(__orig_iter: __wrap_iter_u8_ptr, __iter: *mut u8) -> __wrap_iter_u8_ptr {
    __rewrap_iter_4211(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0d4c(
    __orig_iter: __wrap_iter_MemoryRange_ptr,
    __iter: *mut MemoryRange,
) -> __wrap_iter_MemoryRange_ptr {
    __rewrap_iter_747b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c69c(
    __orig_iter: __wrap_iter_AddressRegion_ptr,
    __iter: *mut AddressRegion,
) -> __wrap_iter_AddressRegion_ptr {
    __rewrap_iter_cdfd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_39ba(
    __orig_iter: __wrap_iter_Tagged_HeapObject_ptr,
    __iter: *mut Tagged_HeapObject,
) -> __wrap_iter_Tagged_HeapObject_ptr {
    __rewrap_iter_3561(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2e13(
    __orig_iter: __wrap_iter_CaseInfo_ptr,
    __iter: *mut CaseInfo,
) -> __wrap_iter_CaseInfo_ptr {
    __rewrap_iter_909e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_eb54(
    __orig_iter: __wrap_iter_WasmCompilationUnit_ptr,
    __iter: *mut WasmCompilationUnit,
) -> __wrap_iter_WasmCompilationUnit_ptr {
    __rewrap_iter_6b1f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_166e(
    __orig_iter: __wrap_iter_WasmExport_ptr,
    __iter: *mut WasmExport,
) -> __wrap_iter_WasmExport_ptr {
    __rewrap_iter_efb3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_32fd(
    __orig_iter: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __iter: move_iterator___wrap_iter_unique_ptr_Task_ptr,
) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
    __rewrap_iter_b815(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_62c1(__orig_iter: move_iterator_1808, __iter: move_iterator_1808) -> move_iterator_1808 {
    __rewrap_iter_9c23(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_64f0(
    __orig_iter: move_iterator___wrap_iter_PooledPage_ptr,
    __iter: move_iterator___wrap_iter_PooledPage_ptr,
) -> move_iterator___wrap_iter_PooledPage_ptr {
    __rewrap_iter_1365(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d16d(__orig_iter: move_iterator_9eee, __iter: move_iterator_9eee) -> move_iterator_9eee {
    __rewrap_iter_9b13(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4624(__orig_iter: move_iterator_02cd, __iter: move_iterator_02cd) -> move_iterator_02cd {
    __rewrap_iter_7b7f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4261(
    __orig_iter: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __iter: *mut *mut pair_const_PendingAssessment_ptr_i32,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    __rewrap_iter_b0f7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f996(
    __orig_iter: *mut pair_i32_usize,
    __iter: *mut pair_i32_usize,
) -> *mut pair_i32_usize {
    __rewrap_iter_4088(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9e1b(
    __orig_iter: *mut pair_i32_Node_ptr,
    __iter: *mut pair_i32_Node_ptr,
) -> *mut pair_i32_Node_ptr {
    __rewrap_iter_4865(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4080(
    __orig_iter: *mut *mut pair_i32_V8StackTraceId,
    __iter: *mut *mut pair_i32_V8StackTraceId,
) -> *mut *mut pair_i32_V8StackTraceId {
    __rewrap_iter_6c09(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a6e0(
    __orig_iter: *mut pair_span_const_u8_span_const_u8,
    __iter: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    __rewrap_iter_7cb4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4014(
    __orig_iter: *mut pair_span_const_u8_f2cd,
    __iter: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __rewrap_iter_db20(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_243c(
    __orig_iter: *mut __Cr_pair_fn_void_ptr_0232b,
    __iter: *mut __Cr_pair_fn_void_ptr_0232b,
) -> *mut __Cr_pair_fn_void_ptr_0232b {
    __rewrap_iter_6dfd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b8a2(
    __orig_iter: *mut *mut pair_usize_usize,
    __iter: *mut *mut pair_usize_usize,
) -> *mut *mut pair_usize_usize {
    __rewrap_iter_725c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_00e4(
    __orig_iter: *mut pair_InstanceType_MapRef,
    __iter: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    __rewrap_iter_cf5e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_819b(
    __orig_iter: *mut *mut pair_Tagged_String__i32,
    __iter: *mut *mut pair_Tagged_String__i32,
) -> *mut *mut pair_Tagged_String__i32 {
    __rewrap_iter_7828(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bcda(
    __orig_iter: *mut *mut pair_Nestability_unique_ptr_Task,
    __iter: *mut *mut pair_Nestability_unique_ptr_Task,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    __rewrap_iter_9f54(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8d36(
    __orig_iter: *mut pair_Nestability_unique_ptr_Task,
    __iter: *mut pair_Nestability_unique_ptr_Task,
) -> *mut pair_Nestability_unique_ptr_Task {
    __rewrap_iter_659f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_742a(
    __orig_iter: *mut __Cr_pair_fn_void_ptr_b2c61,
    __iter: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __rewrap_iter_efac(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a813(
    __orig_iter: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __iter: *mut *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    __rewrap_iter_2481(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_def5(
    __orig_iter: *mut __Cr_pair_fn_void_ptr_77475,
    __iter: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __rewrap_iter_2f0e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7b09(
    __orig_iter: reverse_iterator_pair_i32_Node_ptr_ptr,
    __iter: reverse_iterator_pair_i32_Node_ptr_ptr,
) -> reverse_iterator_pair_i32_Node_ptr_ptr {
    __rewrap_iter_3e94(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_43f7(
    __orig_iter: reverse_iterator_1bb5,
    __iter: reverse_iterator_1bb5,
) -> reverse_iterator_1bb5 {
    __rewrap_iter_7dd9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2342(
    __orig_iter: reverse_iterator_ca97,
    __iter: reverse_iterator_ca97,
) -> reverse_iterator_ca97 {
    __rewrap_iter_411c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d739(
    __orig_iter: reverse_iterator_CaseInfo_ptr,
    __iter: reverse_iterator_CaseInfo_ptr,
) -> reverse_iterator_CaseInfo_ptr {
    __rewrap_iter_ed9c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9627(
    __orig_iter: reverse_iterator_Case_ptr,
    __iter: reverse_iterator_Case_ptr,
) -> reverse_iterator_Case_ptr {
    __rewrap_iter_51fc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ab94(
    __orig_iter: reverse_iterator_Tree_ptr_ptr,
    __iter: reverse_iterator_Tree_ptr_ptr,
) -> reverse_iterator_Tree_ptr_ptr {
    __rewrap_iter_3981(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_16da(
    __orig_iter: reverse_iterator_WasmExport_ptr,
    __iter: reverse_iterator_WasmExport_ptr,
) -> reverse_iterator_WasmExport_ptr {
    __rewrap_iter_7261(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3c6f(
    __orig_iter: *mut shared_ptr_StackFrame,
    __iter: *mut shared_ptr_StackFrame,
) -> *mut shared_ptr_StackFrame {
    __rewrap_iter_357a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_string_ptr_string_ptr_string_ptr(
    __orig_iter: *mut string,
    __iter: *mut string,
) -> *mut string {
    __rewrap_iter_string_ptr_6f15(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1f18(
    __orig_iter: *mut tuple_ValueNode_ptr_i32,
    __iter: *mut tuple_ValueNode_ptr_i32,
) -> *mut tuple_ValueNode_ptr_i32 {
    __rewrap_iter_34a7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c3b8(
    __orig_iter: *mut unique_ptr_array_PersistentNode_256,
    __iter: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __rewrap_iter_e30a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bf23_unique_ptr_IdleTask_ptr_ptr(
    __orig_iter: *mut *mut unique_ptr_IdleTask,
    __iter: *mut *mut unique_ptr_IdleTask,
) -> *mut *mut unique_ptr_IdleTask {
    __rewrap_iter_3bee(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_de0f(
    __orig_iter: *mut *mut __Cr_unique_ptr_Task_abff1,
    __iter: *mut *mut __Cr_unique_ptr_Task_abff1,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    __rewrap_iter_49b1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3b39(
    __orig_iter: *mut __Cr_unique_ptr_Task_abff1,
    __iter: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    __rewrap_iter_d11b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bf23(
    __orig_iter: *mut unique_ptr_CpuProfile,
    __iter: *mut unique_ptr_CpuProfile,
) -> *mut unique_ptr_CpuProfile {
    __rewrap_iter_981f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a276(
    __orig_iter: *mut unique_ptr_HeapSnapshot,
    __iter: *mut unique_ptr_HeapSnapshot,
) -> *mut unique_ptr_HeapSnapshot {
    __rewrap_iter_e653(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1c2f(
    __orig_iter: *mut *mut unique_ptr_TurbofanCompilationJob,
    __iter: *mut *mut unique_ptr_TurbofanCompilationJob,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    __rewrap_iter_0f82(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3687(
    __orig_iter: *mut *mut unique_ptr_DelayedEventBase,
    __iter: *mut *mut unique_ptr_DelayedEventBase,
) -> *mut *mut unique_ptr_DelayedEventBase {
    __rewrap_iter_2b69(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_31ea(
    __orig_iter: *mut unique_ptr_CompilationEventCallback,
    __iter: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __rewrap_iter_296f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a4ca(
    __orig_iter: *mut *mut unique_ptr_V8ConsoleMessage,
    __iter: *mut *mut unique_ptr_V8ConsoleMessage,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    __rewrap_iter_e5bd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2d38(
    __orig_iter: *mut unique_ptr_Inspectable,
    __iter: *mut unique_ptr_Inspectable,
) -> *mut unique_ptr_Inspectable {
    __rewrap_iter_bc31(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5fd7(
    __orig_iter: *mut variant_HistogramUpdate_4b84,
    __iter: *mut variant_HistogramUpdate_4b84,
) -> *mut variant_HistogramUpdate_4b84 {
    __rewrap_iter_31ce(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3aa7(
    __orig_iter: *mut *mut vector_DeserializationUnit,
    __iter: *mut *mut vector_DeserializationUnit,
) -> *mut *mut vector_DeserializationUnit {
    __rewrap_iter_524d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_u8_ptr_u8_ptr_u8_ptr(__orig_iter: *mut u8, __iter: *mut u8) -> *mut u8 {
    __rewrap_iter_u8_ptr_u8_ptr_62e3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_u32_ptr_u32_ptr_u32_ptr(__orig_iter: *mut u32, __iter: *mut u32) -> *mut u32 {
    __rewrap_iter_u32_ptr_u32_ptr_7e41(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_usize_ptr_ptr_ae78(
    __orig_iter: *mut *mut usize,
    __iter: *mut *mut usize,
) -> *mut *mut usize {
    __rewrap_iter_usize_ptr_ptr_fdbd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_usize_ptr_usize_ptr_usize_ptr(__orig_iter: *mut usize, __iter: *mut usize) -> *mut usize {
    __rewrap_iter_usize_ptr_52c7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Node_ptr_ptr_2a82(
    __orig_iter: *mut *mut AllocationProfile_Node,
    __iter: *mut *mut AllocationProfile_Node,
) -> *mut *mut AllocationProfile_Node {
    __rewrap_iter_Node_ptr_ptr_d37e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ba87(
    __orig_iter: *mut CpuProfileDeoptFrame,
    __iter: *mut CpuProfileDeoptFrame,
) -> *mut CpuProfileDeoptFrame {
    __rewrap_iter_6f99(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_eb8b(
    __orig_iter: *mut Isolate_UseCounterFeature,
    __iter: *mut Isolate_UseCounterFeature,
) -> *mut Isolate_UseCounterFeature {
    __rewrap_iter_d1c4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_MemoryRange_ptr_2e73(
    __orig_iter: *mut MemoryRange,
    __iter: *mut MemoryRange,
) -> *mut MemoryRange {
    __rewrap_iter_MemoryRange_ptr_12e0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_51d9(__orig_iter: *mut AddressRegion, __iter: *mut AddressRegion) -> *mut AddressRegion {
    __rewrap_iter_e2ae(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_61fe(
    __orig_iter: *mut Vector_const_u8,
    __iter: *mut Vector_const_u8,
) -> *mut Vector_const_u8 {
    __rewrap_iter_8c05(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d99e(
    __orig_iter: *mut AllocationCounter_AllocationObserverCounter,
    __iter: *mut AllocationCounter_AllocationObserverCounter,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __rewrap_iter_4537(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Cluster_ptr_ptr_8b31(
    __orig_iter: *mut *mut Cluster,
    __iter: *mut *mut Cluster,
) -> *mut *mut Cluster {
    __rewrap_iter_Cluster_ptr_ptr_5ab2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_996c(
    __orig_iter: *mut ContinuationRecord,
    __iter: *mut ContinuationRecord,
) -> *mut ContinuationRecord {
    __rewrap_iter_2e39(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9e3a(
    __orig_iter: *mut *mut CpuProfile_SampleInfo,
    __iter: *mut *mut CpuProfile_SampleInfo,
) -> *mut *mut CpuProfile_SampleInfo {
    __rewrap_iter_a303(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_cf37(
    __orig_iter: *mut *mut DeoptimizationLiteral,
    __iter: *mut *mut DeoptimizationLiteral,
) -> *mut *mut DeoptimizationLiteral {
    __rewrap_iter_fa5d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Flag_ptr_Flag_ptr_Flag_ptr(__orig_iter: *mut Flag, __iter: *mut Flag) -> *mut Flag {
    __rewrap_iter_Flag_ptr_dea8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_FrameSummary_ptr_deeb(
    __orig_iter: *mut FrameSummary,
    __iter: *mut FrameSummary,
) -> *mut FrameSummary {
    __rewrap_iter_FrameSummary_ptr_568d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ea88(
    __orig_iter: *mut *mut Handle_InState_SourceTextModule_5_6,
    __iter: *mut *mut Handle_InState_SourceTextModule_5_6,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    __rewrap_iter_b6fe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fbcb(
    __orig_iter: *mut *mut Handle_TrustedObject,
    __iter: *mut *mut Handle_TrustedObject,
) -> *mut *mut Handle_TrustedObject {
    __rewrap_iter_a43f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f2e6(
    __orig_iter: *mut *mut HeapEntry,
    __iter: *mut *mut HeapEntry,
) -> *mut *mut HeapEntry {
    __rewrap_iter_f94b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0d6d(
    __orig_iter: *mut *mut HeapGraphEdge,
    __iter: *mut *mut HeapGraphEdge,
) -> *mut *mut HeapGraphEdge {
    __rewrap_iter_4443(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4207(
    __orig_iter: *mut *mut HeapObjectAllocationTracker,
    __iter: *mut *mut HeapObjectAllocationTracker,
) -> *mut *mut HeapObjectAllocationTracker {
    __rewrap_iter_15cd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_EntryInfo_ptr_dc05(
    __orig_iter: *mut HeapObjectsMap_EntryInfo,
    __iter: *mut HeapObjectsMap_EntryInfo,
) -> *mut HeapObjectsMap_EntryInfo {
    __rewrap_iter_EntryInfo_ptr_1048(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2fab(
    __orig_iter: *mut *mut LargePage,
    __iter: *mut *mut LargePage,
) -> *mut *mut LargePage {
    __rewrap_iter_2ba5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Job_ptr_ptr_5552(
    __orig_iter: *mut *mut LazyCompileDispatcher_Job,
    __iter: *mut *mut LazyCompileDispatcher_Job,
) -> *mut *mut LazyCompileDispatcher_Job {
    __rewrap_iter_Job_ptr_ptr_20ee(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a2c5(
    __orig_iter: *mut *mut LogEventListener,
    __iter: *mut *mut LogEventListener,
) -> *mut *mut LogEventListener {
    __rewrap_iter_930f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f6bf(
    __orig_iter: *mut MachineRepresentation,
    __iter: *mut MachineRepresentation,
) -> *mut MachineRepresentation {
    __rewrap_iter_5a8f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fa79(
    __orig_iter: *mut MemoryPool_PooledVirtualMemory,
    __iter: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __rewrap_iter_2632(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6cf4(
    __orig_iter: *mut *mut MutablePage,
    __iter: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    __rewrap_iter_3e35(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9dd6(
    __orig_iter: *const *mut MutablePage,
    __iter: *const *mut MutablePage,
) -> *const *mut MutablePage {
    __rewrap_iter_fd42(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_37d2(
    __orig_iter: *mut *mut NormalPage,
    __iter: *mut *mut NormalPage,
) -> *mut *mut NormalPage {
    __rewrap_iter_513c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_PooledPage_ptr_8975(
    __orig_iter: *mut PooledPage,
    __iter: *mut PooledPage,
) -> *mut PooledPage {
    __rewrap_iter_PooledPage_ptr_348b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a144(
    __orig_iter: *const *mut ReadOnlyPage,
    __iter: *const *mut ReadOnlyPage,
) -> *const *mut ReadOnlyPage {
    __rewrap_iter_41c0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6e35(
    __orig_iter: *mut *mut SafepointTableBuilder_CompressedEntry,
    __iter: *mut *mut SafepointTableBuilder_CompressedEntry,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    __rewrap_iter_7c9c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f6cc(
    __orig_iter: *mut Tagged_Context,
    __iter: *mut Tagged_Context,
) -> *mut Tagged_Context {
    __rewrap_iter_bd01(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6799(
    __orig_iter: *mut Tagged_HeapObject,
    __iter: *mut Tagged_HeapObject,
) -> *mut Tagged_HeapObject {
    __rewrap_iter_9337(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e5c1(
    __orig_iter: *mut Tagged_NativeContext,
    __iter: *mut Tagged_NativeContext,
) -> *mut Tagged_NativeContext {
    __rewrap_iter_bf80(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_22f3(
    __orig_iter: *mut *mut *mut TurbofanCompilationJob,
    __iter: *mut *mut *mut TurbofanCompilationJob,
) -> *mut *mut *mut TurbofanCompilationJob {
    __rewrap_iter_41a9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ee5f(
    __orig_iter: *mut *mut TurbofanCompilationJob,
    __iter: *mut *mut TurbofanCompilationJob,
) -> *mut *mut TurbofanCompilationJob {
    __rewrap_iter_9f7d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Zone_ptr_ptr_be57(__orig_iter: *mut *mut Zone, __iter: *mut *mut Zone) -> *mut *mut Zone {
    __rewrap_iter_Zone_ptr_ptr_3871(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_38a1(
    __orig_iter: *mut *mut *mut BasicBlock,
    __iter: *mut *mut *mut BasicBlock,
) -> *mut *mut *mut BasicBlock {
    __rewrap_iter_287b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9e22(
    __orig_iter: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __iter: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    __rewrap_iter_7e21(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9a53(
    __orig_iter: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __iter: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    __rewrap_iter_553e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0b17(
    __orig_iter: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __iter: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    __rewrap_iter_9632(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_CaseInfo_ptr_7834(__orig_iter: *mut CaseInfo, __iter: *mut CaseInfo) -> *mut CaseInfo {
    __rewrap_iter_CaseInfo_ptr_dc80(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6852(
    __orig_iter: *mut *mut ControlEquivalence_DFSStackEntry,
    __iter: *mut *mut ControlEquivalence_DFSStackEntry,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    __rewrap_iter_b5bd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6b02(
    __orig_iter: *mut *mut *mut DeoptimizationExit,
    __iter: *mut *mut *mut DeoptimizationExit,
) -> *mut *mut *mut DeoptimizationExit {
    __rewrap_iter_5880(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8695(
    __orig_iter: *mut *mut EffectGraphReducer_NodeState,
    __iter: *mut *mut EffectGraphReducer_NodeState,
) -> *mut *mut EffectGraphReducer_NodeState {
    __rewrap_iter_7bc7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2ea4(
    __orig_iter: *mut *mut GraphReducer_NodeState,
    __iter: *mut *mut GraphReducer_NodeState,
) -> *mut *mut GraphReducer_NodeState {
    __rewrap_iter_6011(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_848b(
    __orig_iter: *mut *mut Instruction,
    __iter: *mut *mut Instruction,
) -> *mut *mut Instruction {
    __rewrap_iter_6a04(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_87ea(
    __orig_iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __iter: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __rewrap_iter_c90d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ffbd(
    __orig_iter: *mut *mut MoveOperands,
    __iter: *mut *mut MoveOperands,
) -> *mut *mut MoveOperands {
    __rewrap_iter_e81c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Node_ptr_ptr_ptr_4cfe(
    __orig_iter: *mut *mut *mut Node,
    __iter: *mut *mut *mut Node,
) -> *mut *mut *mut Node {
    __rewrap_iter_Node_ptr_ptr_ptr_c13e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Node_ptr_ptr_0b32(__orig_iter: *mut *mut Node, __iter: *mut *mut Node) -> *mut *mut Node {
    __rewrap_iter_Node_ptr_ptr_c16f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d436(__orig_iter: *const *mut Node, __iter: *const *mut Node) -> *const *mut Node {
    __rewrap_iter_361e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3455(
    __orig_iter: *mut *mut ObjectData,
    __iter: *mut *mut ObjectData,
) -> *mut *mut ObjectData {
    __rewrap_iter_3eed(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1ad2(
    __orig_iter: *mut *mut RepresentationSelector_NodeState,
    __iter: *mut *mut RepresentationSelector_NodeState,
) -> *mut *mut RepresentationSelector_NodeState {
    __rewrap_iter_eb87(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_07d9(
    __orig_iter: *mut *mut RpoNumber,
    __iter: *mut *mut RpoNumber,
) -> *mut *mut RpoNumber {
    __rewrap_iter_efeb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_UseInterval_ptr_0ce4(
    __orig_iter: *mut UseInterval,
    __iter: *mut UseInterval,
) -> *mut UseInterval {
    __rewrap_iter_UseInterval_ptr_a10d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b69d(
    __orig_iter: *mut *mut UsePosition,
    __iter: *mut *mut UsePosition,
) -> *mut *mut UsePosition {
    __rewrap_iter_3bf9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Block_ptr_ptr_395e(
    __orig_iter: *mut *mut Block,
    __iter: *mut *mut Block,
) -> *mut *mut Block {
    __rewrap_iter_Block_ptr_ptr_28c8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_OpIndex_ptr_ptr_5047(
    __orig_iter: *mut *mut OpIndex,
    __iter: *mut *mut OpIndex,
) -> *mut *mut OpIndex {
    __rewrap_iter_OpIndex_ptr_ptr_9b78(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_OpIndex_ptr_156b(__orig_iter: *mut OpIndex, __iter: *mut OpIndex) -> *mut OpIndex {
    __rewrap_iter_OpIndex_ptr_e674(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f5ab(
    __orig_iter: *mut *mut SnapshotTable_bool_SnapshotData,
    __iter: *mut *mut SnapshotTable_bool_SnapshotData,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    __rewrap_iter_a179(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_aad9(
    __orig_iter: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __iter: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    __rewrap_iter_2286(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_cc20(
    __orig_iter: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __iter: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    __rewrap_iter_5f6d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c23c(
    __orig_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    __rewrap_iter_2f38(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_221a(
    __orig_iter: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __iter: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    __rewrap_iter_cda1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_48a4(
    __orig_iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __iter: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    __rewrap_iter_33c2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_25d2(
    __orig_iter: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __iter: *mut *mut SnapshotTable_8e6a_SnapshotData,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    __rewrap_iter_d2c3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d771(
    __orig_iter: *mut *mut SnapshotTable_Type_SnapshotData,
    __iter: *mut *mut SnapshotTable_Type_SnapshotData,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    __rewrap_iter_0b03(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2ac3(
    __orig_iter: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __iter: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    __rewrap_iter_c38b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f895(
    __orig_iter: *mut *mut FieldValuesTable_SnapshotData,
    __iter: *mut *mut FieldValuesTable_SnapshotData,
) -> *mut *mut FieldValuesTable_SnapshotData {
    __rewrap_iter_353b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3771(
    __orig_iter: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __iter: *mut *mut SnapshotTable_ValueType_SnapshotData,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    __rewrap_iter_e951(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6949(
    __orig_iter: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_bool_NoKeyData,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    __rewrap_iter_dd83(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_af18(
    __orig_iter: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    __rewrap_iter_1728(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_373a(
    __orig_iter: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    __rewrap_iter_556e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0c4d(
    __orig_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    __rewrap_iter_c14b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_181c(
    __orig_iter: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __iter: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    __rewrap_iter_3513(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c6aa(
    __orig_iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __iter: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    __rewrap_iter_180c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_53b8(
    __orig_iter: *mut *mut SnapshotTableEntry_9c35,
    __iter: *mut *mut SnapshotTableEntry_9c35,
) -> *mut *mut SnapshotTableEntry_9c35 {
    __rewrap_iter_368d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9973(
    __orig_iter: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_Type_NoKeyData,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    __rewrap_iter_be94(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_26df(
    __orig_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    __rewrap_iter_b711(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2e0e(
    __orig_iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __iter: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    __rewrap_iter_6fa4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2a01(
    __orig_iter: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __iter: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    __rewrap_iter_065f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Case_ptr_Case_ptr_Case_ptr(
    __orig_iter: *mut SwitchOp_Case,
    __iter: *mut SwitchOp_Case,
) -> *mut SwitchOp_Case {
    __rewrap_iter_Case_ptr_68b1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_V_Object_ptr_05f9(__orig_iter: *mut V_Object, __iter: *mut V_Object) -> *mut V_Object {
    __rewrap_iter_V_Object_ptr_63d8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b463(
    __orig_iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __iter: *mut WasmShuffleAnalyzer_ShuffleWindow,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    __rewrap_iter_94c3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0280(
    __orig_iter: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __iter: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    __rewrap_iter_af99(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a21d(
    __orig_iter: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __iter: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock {
    __rewrap_iter_db7b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1908(
    __orig_iter: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __iter: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> *const *mut crate::src::maglev::maglev_basic_block::BasicBlock {
    __rewrap_iter_c5ec(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_437f(
    __orig_iter: *mut *mut *mut LoopEffects,
    __iter: *mut *mut *mut LoopEffects,
) -> *mut *mut *mut LoopEffects {
    __rewrap_iter_2b9f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e38f(
    __orig_iter: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __iter: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    __rewrap_iter_d6b2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Node_ptr_ptr_1181(
    __orig_iter: *mut *mut crate::src::maglev::maglev_ir::Node,
    __iter: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    __rewrap_iter_Node_ptr_ptr_8471(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0ed4(
    __orig_iter: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __iter: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __rewrap_iter_9431(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0743(
    __orig_iter: *const *mut SubgraphBase_3fd1_Variable,
    __iter: *const *mut SubgraphBase_3fd1_Variable,
) -> *const *mut SubgraphBase_3fd1_Variable {
    __rewrap_iter_f3c3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ebce(
    __orig_iter: *mut *mut ValueNode,
    __iter: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    __rewrap_iter_666b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Interval_ptr_7698(__orig_iter: *mut Interval, __iter: *mut Interval) -> *mut Interval {
    __rewrap_iter_Interval_ptr_6c2e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Tree_ptr_ptr_99f3(__orig_iter: *mut *mut Tree, __iter: *mut *mut Tree) -> *mut *mut Tree {
    __rewrap_iter_Tree_ptr_ptr_d128(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f661(
    __orig_iter: *mut WeakScriptHandle,
    __iter: *mut WeakScriptHandle,
) -> *mut WeakScriptHandle {
    __rewrap_iter_84ea(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_CallTarget_ptr_2780(
    __orig_iter: *mut CallTarget,
    __iter: *mut CallTarget,
) -> *mut CallTarget {
    __rewrap_iter_CallTarget_ptr_ea7b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_701a(
    __orig_iter: *mut DebugInfoImpl_CachedDebuggingCode,
    __iter: *mut DebugInfoImpl_CachedDebuggingCode,
) -> *mut DebugInfoImpl_CachedDebuggingCode {
    __rewrap_iter_0275(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Value_ptr_Value_ptr_Value_ptr(
    __orig_iter: *mut DebugSideTable_Entry_Value,
    __iter: *mut DebugSideTable_Entry_Value,
) -> *mut DebugSideTable_Entry_Value {
    __rewrap_iter_Value_ptr_1acc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b47a(
    __orig_iter: *mut DeserializationUnit,
    __iter: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    __rewrap_iter_31b1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0b26(
    __orig_iter: *mut LiftoffVarState,
    __iter: *mut LiftoffVarState,
) -> *mut LiftoffVarState {
    __rewrap_iter_3a27(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a3e1(
    __orig_iter: *mut UnpublishedWasmCode,
    __iter: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    __rewrap_iter_d445(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ValueType_ptr_4084(__orig_iter: *mut ValueType, __iter: *mut ValueType) -> *mut ValueType {
    __rewrap_iter_ValueType_ptr_fa87(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_WasmCode_ptr_ptr_4b25(
    __orig_iter: *mut *mut WasmCode,
    __iter: *mut *mut WasmCode,
) -> *mut *mut WasmCode {
    __rewrap_iter_WasmCode_ptr_ptr_4c24(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5fee(
    __orig_iter: *mut WasmCompilationUnit,
    __iter: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    __rewrap_iter_53ee(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_WasmExport_ptr_3fae(
    __orig_iter: *mut WasmExport,
    __iter: *mut WasmExport,
) -> *mut WasmExport {
    __rewrap_iter_WasmExport_ptr_fc23(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Sampler_ptr_ptr_bd2e(
    __orig_iter: *mut *mut Sampler,
    __iter: *mut *mut Sampler,
) -> *mut *mut Sampler {
    __rewrap_iter_Sampler_ptr_ptr_cc28(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_State_ptr_ptr_70a9(
    __orig_iter: *mut *mut State,
    __iter: *mut *mut State,
) -> *mut *mut State {
    __rewrap_iter_State_ptr_ptr_01ca(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_String16_ptr_19fd(__orig_iter: *mut String16, __iter: *mut String16) -> *mut String16 {
    __rewrap_iter_String16_ptr_9081(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a790(
    __orig_iter: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __iter: *mut *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    __rewrap_iter_7bc2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d00c(
    __orig_iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __iter: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __rewrap_iter_c0e9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4004(
    __orig_iter: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __iter: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) -> *mut V8ProfilerAgentImpl_ProfileDescriptor {
    __rewrap_iter_88f5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fn_ptr_fn_ptr_fn_ptr(
    __orig_iter: *mut Option<unsafe fn(*mut Isolate)>,
    __iter: *mut Option<unsafe fn(*mut Isolate)>,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    __rewrap_iter_fn_ptr_fn_ptr_252e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_fn_ptr_99b9(
    __orig_iter: *const Option<unsafe fn(*mut Isolate)>,
    __iter: *const Option<unsafe fn(*mut Isolate)>,
) -> *const Option<unsafe fn(*mut Isolate)> {
    __rewrap_iter_const_fn_ptr_3a3d(__orig_iter, __iter)
}

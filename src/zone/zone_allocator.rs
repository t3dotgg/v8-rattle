// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-allocator.h

use crate::lib::forward_list::{__forward_list_node_399f, __forward_list_node_564b};
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::register_allocator::LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount;
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Simd128ShuffleOp;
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
use crate::src::copies::lib::__hash_table::{
    __hash_node_037c, __hash_node_099e, __hash_node_0b1f, __hash_node_139e, __hash_node_1ab5, __hash_node_2d10,
    __hash_node_3796, __hash_node_3a4a, __hash_node_40ef, __hash_node_4776, __hash_node_4a64, __hash_node_4d2b,
    __hash_node_604b, __hash_node_63f1, __hash_node_6e05, __hash_node_7449, __hash_node_7906, __hash_node_7afb,
    __hash_node_8ce2, __hash_node_8e58, __hash_node_9076, __hash_node_922c, __hash_node_9eb7,
    __hash_node_Handle_Module_void_ptr, __hash_node_Handle_String__void_ptr,
    __hash_node_InlinedAllocation_ptr_void_ptr, __hash_node_Node_ptr_void_ptr, __hash_node_OpIndex_void_ptr,
    __hash_node_Tagged_SourceTextModule_void_ptr, __hash_node_b561, __hash_node_b6b4, __hash_node_b983,
    __hash_node_baea, __hash_node_base_00db, __hash_node_base_11ab, __hash_node_base_1206, __hash_node_base_1402,
    __hash_node_base_1d6a, __hash_node_base_1fcb, __hash_node_base_216b, __hash_node_base_23a4, __hash_node_base_240e,
    __hash_node_base_2aa0, __hash_node_base_32de, __hash_node_base_343e, __hash_node_base_3cb5, __hash_node_base_3e37,
    __hash_node_base_3e5e, __hash_node_base_40d4, __hash_node_base_4107, __hash_node_base_4707, __hash_node_base_48e7,
    __hash_node_base_4974, __hash_node_base_4c23, __hash_node_base_624e, __hash_node_base_6dec, __hash_node_base_6e17,
    __hash_node_base_7c32, __hash_node_base_83ab, __hash_node_base_8480, __hash_node_base_8948, __hash_node_base_8d79,
    __hash_node_base_920d, __hash_node_base_9321, __hash_node_base_972f,
    __hash_node_base___hash_node_OpIndex_void_ptr_ptr, __hash_node_base_a8e8, __hash_node_base_b8d3,
    __hash_node_base_b91b, __hash_node_base_b990, __hash_node_base_bb67, __hash_node_base_c8a3, __hash_node_base_c997,
    __hash_node_base_c9f8, __hash_node_base_d69b, __hash_node_base_d7d3, __hash_node_base_d89f, __hash_node_base_f731,
    __hash_node_base_fdff, __hash_node_c253, __hash_node_const_Operation_ptr_void_ptr, __hash_node_d8d5,
    __hash_node_d966, __hash_node_dcad, __hash_node_e137, __hash_node_e151, __hash_node_e6c1, __hash_node_eacd,
    __hash_node_f43b, __hash_node_f869,
};
use crate::src::copies::lib::__tree::{
    __tree_node_00c2, __tree_node_084e, __tree_node_117c, __tree_node_1af7, __tree_node_24fd, __tree_node_2807,
    __tree_node_2cbb, __tree_node_3004, __tree_node_3144, __tree_node_36ca, __tree_node_384f, __tree_node_3baf,
    __tree_node_3bdf, __tree_node_44d3, __tree_node_47d6, __tree_node_47e4, __tree_node_48d6, __tree_node_4a0d,
    __tree_node_4ae9, __tree_node_5033, __tree_node_5333, __tree_node_53ab, __tree_node_5666, __tree_node_59ea,
    __tree_node_5e68, __tree_node_6270, __tree_node_685b, __tree_node_6ae1, __tree_node_6d9e, __tree_node_732c,
    __tree_node_73e4, __tree_node_817c, __tree_node_8291, __tree_node_8293, __tree_node_8be6, __tree_node_9127,
    __tree_node_954c, __tree_node_967c, __tree_node_97ae, __tree_node_Candidate_void_ptr,
    __tree_node_Handle_SourceTextModule_void_ptr, __tree_node_Impl_ptr_void_ptr,
    __tree_node_InlinedAllocation_ptr_void_ptr, __tree_node_InstructionOperand_void_ptr,
    __tree_node_LiveRange_ptr_void_ptr, __tree_node_Node_ptr_void_ptr, __tree_node_OpIndex_void_ptr,
    __tree_node_PropertyKey_void_ptr, __tree_node_RpoNumber_void_ptr, __tree_node_StoreLoadInfo_StoreOp_void_ptr,
    __tree_node_ValueNode_ptr_void_ptr, __tree_node___value_type_f64_u32_void_ptr,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node___value_type_u32_bool_void_ptr, __tree_node_a021,
    __tree_node_a2d9, __tree_node_a337, __tree_node_a56f, __tree_node_ae1d, __tree_node_b09d, __tree_node_b6f5,
    __tree_node_b798, __tree_node_ba8e, __tree_node_bafa, __tree_node_bb96, __tree_node_c9a1,
    __tree_node_const_Block_ptr_void_ptr, __tree_node_d1cc, __tree_node_d1ff, __tree_node_d317, __tree_node_d506,
    __tree_node_daaa, __tree_node_e44b, __tree_node_ebeb, __tree_node_f711, __tree_node_i32_void_ptr,
    __tree_node_tuple_ValueNode_ptr_i32_void_ptr, __tree_node_u32_void_ptr,
};
use crate::src::copies::lib::__utility::pair::{pair_ValueNode_ptr_Field, pair_const_PendingAssessment_ptr_i32};
use crate::src::copies::lib::list::{
    __list_node_BFEntry_void_ptr, __list_node_Bracket_void_ptr, __list_node_BytecodeLabel_void_ptr,
    __list_node_Lookaround_ptr_void_ptr, __list_node_u32_void_ptr,
};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType_4;
use crate::src::handles::handles::{Handle_InState_SourceTextModule_5_6, Handle_TrustedObject};
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::InlinedAllocation;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::parsing::parser::Parser_ExportClauseData;
use crate::src::regexp::regexp_ast::{Interval, Tree};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::zone::zone::Zone;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType_8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_RangeUseCount {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_AlignedType_4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_AlignedType_8 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneBoolAllocator {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_i8 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_const_AstModuleRequest_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_const_CompilationDependency_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_const_Block_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_const_Operation_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_const_Simd128ShuffleOp_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_i32_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntAllocator {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_fa7f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_bcd9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8810 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a6c9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c89d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b70a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c608 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3a77 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0488 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8f5f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f9a1 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_dc5d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5341 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_430f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e4fe {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8b22 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_be4c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2a6a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9d05 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2114 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f1f7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0d47 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_65ab {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_41ea {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1196 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_722a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_19d4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3017 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e04b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3977 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0153 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6b57 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f300 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6b99 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0bbb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1438 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_93a8 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7a37 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f7c7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3c33 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1e7d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_92e6_892e6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b033 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_25e1 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_fbb9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___hash_node_Node_ptr_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___hash_node_OpIndex_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a534 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_921c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_998f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5b98 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d039 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b567 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0881 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e9c6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6326 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1929 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_45d3 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0910 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_853c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c0dd {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_69a2 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4e5c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_529e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2399 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0173 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_df1e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0f63 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_525c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f182 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2bc3 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_274d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_515b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0cab {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_aefe {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3337 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8704 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ae93 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a509 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e0b6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ba29 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1336 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0e17 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5ae6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_253a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_55b9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c6e0 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a8ec {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4953 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e91a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4418 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_81f0 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b728 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_81c7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___list_node_u32_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___list_node_Bracket_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_038c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___list_node_BFEntry_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4b8b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1edb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1476 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_i32_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4ce1 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d8d9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_59d4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8355 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4b8e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5546 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8638 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6ca4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_17ba {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_fc4c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3cfb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3a8c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ad02 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_12b7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2701 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1728 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9b06 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_17cb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a8b5 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1244 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d94b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8cb1 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7cd5 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5365 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_87f0 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7cbc {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a354 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2295 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0613 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ab43 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2195 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_03ef {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ba33 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4fd5 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9220 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6e49 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c624 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2d08 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a2f2 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_26f9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8980 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_00b9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_256d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_92ec {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_db9e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1c10 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c3c9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_beba {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5c99 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7f93 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2d17 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9d6e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3144 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a285 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_485c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_bec2 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6299 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_852a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0b7b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7adc {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_bf20 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2b9a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a2fb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_u32_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c082 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_Impl_ptr_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ddaf {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_Candidate_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_eed1 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_Node_ptr_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_RpoNumber_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_OpIndex_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4781 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4ad9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator___tree_node_PropertyKey_void_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b107 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_f64_u32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_OsrScopeState {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_i32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7e77 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_42b5 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6874 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_BasicBlock_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_Environment_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_Constant {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_04bd {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b000 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_Node_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d02e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_PhiMapValue_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6171 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_Variable {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_ContextScopeInfo {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_Int32Constant_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_i32_SmiConstant_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a1d1 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_isize_Node_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_808d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_pair_i32_i8_Node_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4e02 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5776 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f01c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_cd4e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6557 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e599 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5891 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_u32_bool {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_u32_i32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_u32_u32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a91e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d443 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_a316 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8b99 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_47cc {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_u32_State {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_u32_VirtualObject_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_70a8 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_u32_MovableLabel {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_94c0 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5099 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9c54 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9f78 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5c3c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_AstRawString_ptr_i32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_dcaa {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_523c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_da50 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3298 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8e0b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_747b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Tagged_Smi_u32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_MoveKey_Dummy {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_MoveKey_usize {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_85a7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_415e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4765 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3628 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_c355 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_62fd {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f9ef {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_92e6_e92e6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_355f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ed19 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5c1b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_292a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3cb0 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8e37 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Variable_Node_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6e76 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_AllocateOp_ptr_u32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7d2d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Block_ptr_LoopInfo {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2b35 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_819b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_93c7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_OpIndex_usize {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9377 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6a00 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0afe {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_OpIndex_BlockIndex {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5e4d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_9cbb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6244 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3338 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_OpIndex_ValueType {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8101 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e75c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2d93 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_4cc7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7777 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_NodeBase_ptr_OpIndex {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_ObjectField_Key {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_70c4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6b34 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_fa75 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Node_ptr_bool {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Node_ptr_i32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d349 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e4eb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8e04 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_eaf6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6d3c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ff56 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e7ae {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_b844 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Block_ptr_BlockPhis {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7189 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_941c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5449 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_de54 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_399b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3b55 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_eebc {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_1b93 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2516 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_NodeBase_ptr_Snapshot {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f68d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_Phi_ptr_Phi_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_ValueNode_ptr_Field {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_ValueNode_ptr_isize {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_40c4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_039b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_pair_const_ValueNode_ptr_Range {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_3672 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6a40 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_tuple_ValueNode_ptr_i32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_u32 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_usize_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_usize {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DeoptimizationLiteral_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DeoptimizationLiteral {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_edff {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_7468 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_824f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_cb63 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Handle_Module {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Handle_SourceTextModule {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Handle_String_ {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Handle_TrustedObject_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Handle_TrustedObject {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ExportClauseData {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_CompressedEntry_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_CompressedEntry {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Tagged_SourceTextModule {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_BasicBlock_ptr_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_BasicBlock_ptr_501fb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_LoopStackEntry_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_LoopStackEntry {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ExceptionHandler_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ExceptionHandler {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_IteratorsStates_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_IteratorsStates {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Impl_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Bracket {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DFSStackEntry_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DFSStackEntry {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DeoptimizationExit_ptr_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DeoptimizationExit_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_NodeState_ptr_a1832 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_NodeState_51e5d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_NodeState_ptr_eda96 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_NodeState_eceb2 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Instruction_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_InstructionOperand {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ScheduleGraphNode_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Candidate {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_LiveRange_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_MapRef {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Node_ptr_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Node_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_NodeState_ptr_1f5d4 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_NodeState_8067a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_RpoNumber_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_RpoNumber {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Block_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_OpIndex_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_OpIndex {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_f74eb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_83ced {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_ed886 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_f8425 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_d14e3 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_3ff5d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_83857 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_e5487 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_58abb {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_7d3bd {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_f5f0a {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_baff9 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_e48c2 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_46821 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_66755 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_47d44 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_38fea {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_1456b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_1e1ee {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_3346e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_ptr_9e8ac {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_SnapshotData_7338b {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2552 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_bb1f {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_24ec {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_2eb6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_d415 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_190c {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_6d49 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0392 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_47ce {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8d8e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8c0e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0fba {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_cf31 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5ca6 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_0606 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_f384 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8a5e {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_5a78 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_8b9d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_dcd0 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_086d {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_e674 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_StoreLoadInfo_StoreOp {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_V_None_ {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ShuffleWindow {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_BytecodeLabel {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_RegisterInfo_ptr_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_RegisterInfo_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneAllocator_BasicBlock_ptr_34ff7 {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_DeoptFrame_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_InlinedAllocation_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_LoopEffects_ptr_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_LoopEffects_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_HandlerTableEntry_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_HandlerTableEntry {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Phi_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_PropertyKey {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_ValueNode_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_BFEntry {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Interval {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Lookaround_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Tree_ptr {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_Value {
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator_LiftoffVarState {
    pub zone_: *mut Zone,
}

impl ZoneAllocator_RangeUseCount {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_AlignedType_4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_AlignedType_8 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneBoolAllocator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_i8 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_const_AstModuleRequest_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_const_Block_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_const_Operation_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_const_Simd128ShuffleOp_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_i32_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneIntAllocator {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_fa7f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_bcd9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8810 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a6c9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c89d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b70a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c608 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3a77 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0488 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8f5f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f9a1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_dc5d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5341 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_430f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e4fe {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8b22 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_be4c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2a6a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9d05 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2114 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f1f7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0d47 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_65ab {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_41ea {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1196 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_722a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_19d4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3017 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e04b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3977 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0153 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6b57 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f300 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6b99 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0bbb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1438 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_93a8 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7a37 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f7c7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3c33 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1e7d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_92e6_892e6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b033 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_25e1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_fbb9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___hash_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a534 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_921c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_998f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5b98 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d039 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b567 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0881 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e9c6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6326 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1929 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_45d3 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0910 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_853c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c0dd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_69a2 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4e5c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_529e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2399 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0173 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_df1e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0f63 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_525c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f182 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2bc3 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_274d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_515b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0cab {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_aefe {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3337 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8704 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ae93 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a509 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e0b6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ba29 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1336 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0e17 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5ae6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_253a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_55b9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c6e0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a8ec {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4953 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e91a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4418 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_81f0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b728 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_81c7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___list_node_u32_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___list_node_Bracket_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_038c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4b8b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1edb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1476 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4ce1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d8d9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_59d4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8355 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4b8e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5546 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8638 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6ca4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_17ba {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_fc4c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3cfb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3a8c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ad02 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_12b7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2701 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1728 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9b06 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_17cb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a8b5 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1244 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d94b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8cb1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7cd5 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5365 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_87f0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7cbc {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a354 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2295 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0613 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ab43 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2195 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_03ef {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ba33 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4fd5 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9220 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6e49 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c624 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2d08 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a2f2 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_26f9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8980 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_00b9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_256d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_92ec {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_db9e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1c10 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c3c9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_beba {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7f93 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2d17 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9d6e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3144 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a285 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_485c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_bec2 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6299 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_852a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0b7b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7adc {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_bf20 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2b9a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a2fb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c082 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_Impl_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ddaf {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_Candidate_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_eed1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_RpoNumber_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4781 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4ad9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator___tree_node_PropertyKey_void_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b107 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_f64_u32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_OsrScopeState {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7e77 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_42b5 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6874 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_BasicBlock_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_Environment_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_Constant {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_04bd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b000 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d02e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_PhiMapValue_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6171 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_Variable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_ContextScopeInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_Int32Constant_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_i32_SmiConstant_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a1d1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_isize_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_808d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_pair_i32_i8_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4e02 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5776 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f01c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_cd4e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6557 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e599 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5891 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_u32_bool {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_u32_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_u32_u32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a91e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d443 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_a316 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8b99 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_47cc {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_u32_State {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_u32_VirtualObject_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_70a8 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_u32_MovableLabel {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_94c0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5099 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9c54 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9f78 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5c3c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_AstRawString_ptr_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_dcaa {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_523c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_da50 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3298 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8e0b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_747b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Tagged_Smi_u32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_MoveKey_Dummy {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_MoveKey_usize {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_85a7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_415e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4765 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3628 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_c355 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_62fd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f9ef {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_92e6_e92e6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_355f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ed19 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5c1b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_292a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3cb0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8e37 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Variable_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6e76 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_AllocateOp_ptr_u32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7d2d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Block_ptr_LoopInfo {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2b35 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_819b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_93c7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_OpIndex_usize {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9377 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6a00 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0afe {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_OpIndex_BlockIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5e4d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_9cbb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6244 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3338 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_OpIndex_ValueType {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8101 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e75c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2d93 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_4cc7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7777 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_NodeBase_ptr_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_ObjectField_Key {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_70c4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6b34 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_fa75 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Node_ptr_bool {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Node_ptr_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d349 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e4eb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8e04 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_eaf6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6d3c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ff56 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e7ae {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_b844 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Block_ptr_BlockPhis {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7189 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_941c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5449 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_de54 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_399b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3b55 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_eebc {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_1b93 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2516 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f68d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_Phi_ptr_Phi_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_ValueNode_ptr_Field {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_ValueNode_ptr_isize {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_40c4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_039b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_pair_const_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_3672 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6a40 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_usize_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_usize {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_edff {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_7468 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_824f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_cb63 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Handle_Module {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Handle_SourceTextModule {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Handle_String_ {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Handle_TrustedObject_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Handle_TrustedObject {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ExportClauseData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_CompressedEntry_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_CompressedEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Tagged_SourceTextModule {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_BasicBlock_ptr_501fb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_LoopStackEntry_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_LoopStackEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ExceptionHandler_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ExceptionHandler {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_IteratorsStates_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_IteratorsStates {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Impl_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DFSStackEntry_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DFSStackEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DeoptimizationExit_ptr_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DeoptimizationExit_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_NodeState_ptr_a1832 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_NodeState_51e5d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_NodeState_ptr_eda96 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_NodeState_eceb2 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Instruction_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_InstructionOperand {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ScheduleGraphNode_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Candidate {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_LiveRange_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_NodeState_ptr_1f5d4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_NodeState_8067a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_RpoNumber_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Block_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_OpIndex_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_f74eb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_83ced {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_ed886 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_f8425 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_d14e3 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_3ff5d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_83857 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_e5487 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_58abb {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_7d3bd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_f5f0a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_baff9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_e48c2 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_46821 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_66755 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_47d44 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_38fea {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_1456b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_1e1ee {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_3346e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_ptr_9e8ac {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_SnapshotData_7338b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2552 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_bb1f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_24ec {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_2eb6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_d415 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_190c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_6d49 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0392 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_47ce {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8d8e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8c0e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0fba {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_cf31 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5ca6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_0606 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_f384 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8a5e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_5a78 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_8b9d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_dcd0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_086d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_e674 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_StoreLoadInfo_StoreOp {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_V_None_ {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ShuffleWindow {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_BytecodeLabel {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_RegisterInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_RegisterInfo_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl internal_ZoneAllocator_BasicBlock_ptr_34ff7 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_InlinedAllocation_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_LoopEffects_ptr_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_LoopEffects_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_HandlerTableEntry_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_HandlerTableEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Phi_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_PropertyKey {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_ValueNode_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Interval {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Lookaround_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Tree_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_Value {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_LiftoffVarState {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone } }
}

impl ZoneAllocator_AlignedType_4 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_AlignedType_8 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_i8 {
    #[inline]
    pub unsafe fn new_fea1(other: ZoneAllocator_7e77) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_bad2(other: ZoneAllocator_6557) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_u32_u32(other: ZoneAllocator_pair_const_u32_u32) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_AstRawString_ptr_i32(other: ZoneAllocator_pair_const_AstRawString_ptr_i32) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_2193(other: ZoneAllocator_3628) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_8120(other: ZoneAllocator_6e76) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_AllocateOp_ptr_u32(other: ZoneAllocator_pair_const_AllocateOp_ptr_u32) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_e2f6(other: ZoneAllocator_2b35) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_b05c(other: ZoneAllocator_93c7) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_fea4(other: ZoneAllocator_9377) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_OpIndex_BaseData(
        other: internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
    ) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_pair_const_OpIndex_BlockIndex(other: ZoneAllocator_pair_const_OpIndex_BlockIndex) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_b357(other: ZoneAllocator_5e4d) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_6983(other: ZoneAllocator_9cbb) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_c61b(other: ZoneAllocator_6244) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_e0d6(other: ZoneAllocator_3338) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_4a30(other: ZoneAllocator_e75c) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_80f0(other: ZoneAllocator_4cc7) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_ObjectField_Key(other: ZoneAllocator_pair_const_ObjectField_Key) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_pair_const_Block_ptr_BlockPhis(other: ZoneAllocator_pair_const_Block_ptr_BlockPhis) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_9b16(other: ZoneAllocator_7189) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_0fc4(other: ZoneAllocator_941c) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_bd28(other: ZoneAllocator_5449) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_3439(other: ZoneAllocator_de54) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_80a6(other: ZoneAllocator_eebc) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_d63c(other: ZoneAllocator_1b93) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_5bed(other: ZoneAllocator_2516) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_NodeBase_ptr_Snapshot(other: ZoneAllocator_pair_const_NodeBase_ptr_Snapshot) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_d24f(other: ZoneAllocator_f68d) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_pair_const_Phi_ptr_Phi_ptr(other: ZoneAllocator_pair_const_Phi_ptr_Phi_ptr) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_pair_const_ValueNode_ptr_isize(other: ZoneAllocator_pair_const_ValueNode_ptr_isize) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_982b(other: ZoneAllocator_40c4) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_c0be(other: ZoneAllocator_3672) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_u32(other: ZoneAllocator_u32) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_V_None_(other: ZoneAllocator_V_None_) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_BasicBlock_ptr(other: internal_ZoneAllocator_BasicBlock_ptr_34ff7) -> Self {
        Self::new(other.zone())
    }

    #[inline]
    pub unsafe fn new_DeoptFrame_ptr(other: ZoneAllocator_DeoptFrame_ptr) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_Phi_ptr(other: ZoneAllocator_Phi_ptr) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn new_ValueNode_ptr(other: ZoneAllocator_ValueNode_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_i32_ptr {
    #[inline]
    pub unsafe fn new_i32(other: ZoneIntAllocator) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_fa7f {
    #[inline]
    pub unsafe fn new_f71a(other: ZoneAllocator_edff) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_bcd9 {
    #[inline]
    pub unsafe fn new_cd0f(other: ZoneAllocator_cb63) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8810 {
    #[inline]
    pub unsafe fn new_const_CompilationDependency_ptr(other: ZoneAllocator_const_CompilationDependency_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_a6c9 {
    #[inline]
    pub unsafe fn new_const_Operation_ptr(other: ZoneAllocator_const_Operation_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_c89d {
    #[inline]
    pub unsafe fn new_3a77(other: ZoneAllocator_7d2d) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_b70a {
    #[inline]
    pub unsafe fn new_pair_const_Block_ptr_LoopInfo(other: ZoneAllocator_pair_const_Block_ptr_LoopInfo) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_c608 {
    #[inline]
    pub unsafe fn new_97b1(other: ZoneAllocator_819b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3a77 {
    #[inline]
    pub unsafe fn new_3893(other: ZoneAllocator_8101) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0488 {
    #[inline]
    pub unsafe fn new_7be3(other: ZoneAllocator_7777) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8f5f {
    #[inline]
    pub unsafe fn new_pair_const_NodeBase_ptr_OpIndex(other: ZoneAllocator_pair_const_NodeBase_ptr_OpIndex) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_f9a1 {
    #[inline]
    pub unsafe fn new_8e2a(other: ZoneAllocator_42b5) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_dc5d {
    #[inline]
    pub unsafe fn new_pair_const_i32_Constant(other: ZoneAllocator_pair_const_i32_Constant) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_5341 {
    #[inline]
    pub unsafe fn new_6b01(other: ZoneAllocator_b000) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_430f {
    #[inline]
    pub unsafe fn new_pair_const_i32_Node_ptr(other: ZoneAllocator_pair_const_i32_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_e4fe {
    #[inline]
    pub unsafe fn new_f7f0(other: ZoneAllocator_6171) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8b22 {
    #[inline]
    pub unsafe fn new_pair_const_i32_Variable(other: ZoneAllocator_pair_const_i32_Variable) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_be4c {
    #[inline]
    pub unsafe fn new_pair_const_isize_Node_ptr(other: ZoneAllocator_pair_const_isize_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_2a6a {
    #[inline]
    pub unsafe fn new_pair_const_pair_i32_i8_Node_ptr(other: ZoneAllocator_pair_const_pair_i32_i8_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_9d05 {
    #[inline]
    pub unsafe fn new_2e51(other: ZoneAllocator_4e02) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2114 {
    #[inline]
    pub unsafe fn new_20ac(other: ZoneAllocator_5891) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_f1f7 {
    #[inline]
    pub unsafe fn new_pair_const_u32_i32(other: ZoneAllocator_pair_const_u32_i32) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0d47 {
    #[inline]
    pub unsafe fn new_d2f6(other: ZoneAllocator_d443) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_65ab {
    #[inline]
    pub unsafe fn new_790f(other: ZoneAllocator_a316) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_41ea {
    #[inline]
    pub unsafe fn new_pair_const_u32_State(other: ZoneAllocator_pair_const_u32_State) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_1196 {
    #[inline]
    pub unsafe fn new_pair_const_u32_VirtualObject_ptr(other: ZoneAllocator_pair_const_u32_VirtualObject_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_722a {
    #[inline]
    pub unsafe fn new_f321(other: ZoneAllocator_da50) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_19d4 {
    #[inline]
    pub unsafe fn new_9098(other: ZoneAllocator_3298) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3017 {
    #[inline]
    pub unsafe fn new_b951(other: ZoneAllocator_747b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_e04b {
    #[inline]
    pub unsafe fn new_b4e1(other: ZoneAllocator_85a7) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3977 {
    #[inline]
    pub unsafe fn new_7320(other: ZoneAllocator_f9ef) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0153 {
    #[inline]
    pub unsafe fn new_pair_const_Node_ptr_bool(other: ZoneAllocator_pair_const_Node_ptr_bool) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_6b57 {
    #[inline]
    pub unsafe fn new_pair_const_Node_ptr_i32(other: ZoneAllocator_pair_const_Node_ptr_i32) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_f300 {
    #[inline]
    pub unsafe fn new_c096(other: ZoneAllocator_e4eb) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6b99 {
    #[inline]
    pub unsafe fn new_2634(other: ZoneAllocator_5c1b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0bbb {
    #[inline]
    pub unsafe fn new_1bc0(other: ZoneAllocator_292a) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_1438 {
    #[inline]
    pub unsafe fn new_09a9(other: ZoneAllocator_6a00) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_93a8 {
    #[inline]
    pub unsafe fn new_2341(other: ZoneAllocator_0afe) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7a37 {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_PackNode_ptr(other: ZoneAllocator_pair_const_OpIndex_PackNode_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_f7c7 {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_BaseData(
        other: internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f,
    ) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_3c33 {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_ValueType(other: ZoneAllocator_pair_const_OpIndex_ValueType) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_1e7d {
    #[inline]
    pub unsafe fn new_cb7a(other: ZoneAllocator_2d93) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_92e6_892e6 {
    #[inline]
    pub unsafe fn new_4d0f(other: ZoneAllocator_3b55) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_b033 {
    #[inline]
    pub unsafe fn new_Handle_Module(other: ZoneAllocator_Handle_Module) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_25e1 {
    #[inline]
    pub unsafe fn new_Handle_String_(other: ZoneAllocator_Handle_String_) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_fbb9 {
    #[inline]
    pub unsafe fn new_Tagged_SourceTextModule(other: ZoneAllocator_Tagged_SourceTextModule) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator___hash_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr(other: ZoneAllocator_Node_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn new_OpIndex(other: ZoneAllocator_OpIndex) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a534 {
    #[inline]
    pub unsafe fn new_InlinedAllocation_ptr(other: ZoneAllocator_InlinedAllocation_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_921c {
    #[inline]
    pub unsafe fn new_const_CompilationDependency_ptr(other: ZoneAllocator_const_CompilationDependency_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_998f {
    #[inline]
    pub unsafe fn new_const_Operation_ptr(other: ZoneAllocator_const_Operation_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_5b98 {
    #[inline]
    pub unsafe fn new_59b7(other: ZoneAllocator_7d2d) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_d039 {
    #[inline]
    pub unsafe fn new_pair_const_Block_ptr_LoopInfo(other: ZoneAllocator_pair_const_Block_ptr_LoopInfo) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_b567 {
    #[inline]
    pub unsafe fn new_0fd2(other: ZoneAllocator_819b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0881 {
    #[inline]
    pub unsafe fn new_d418(other: ZoneAllocator_8101) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_e9c6 {
    #[inline]
    pub unsafe fn new_f365(other: ZoneAllocator_7777) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6326 {
    #[inline]
    pub unsafe fn new_pair_const_NodeBase_ptr_OpIndex(other: ZoneAllocator_pair_const_NodeBase_ptr_OpIndex) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_1929 {
    #[inline]
    pub unsafe fn new_c6f7(other: ZoneAllocator_42b5) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_45d3 {
    #[inline]
    pub unsafe fn new_pair_const_i32_Constant(other: ZoneAllocator_pair_const_i32_Constant) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_0910 {
    #[inline]
    pub unsafe fn new_8da6(other: ZoneAllocator_b000) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_853c {
    #[inline]
    pub unsafe fn new_pair_const_i32_Node_ptr(other: ZoneAllocator_pair_const_i32_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_c0dd {
    #[inline]
    pub unsafe fn new_c712(other: ZoneAllocator_6171) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_69a2 {
    #[inline]
    pub unsafe fn new_pair_const_i32_Variable(other: ZoneAllocator_pair_const_i32_Variable) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_4e5c {
    #[inline]
    pub unsafe fn new_pair_const_isize_Node_ptr(other: ZoneAllocator_pair_const_isize_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_529e {
    #[inline]
    pub unsafe fn new_pair_const_pair_i32_i8_Node_ptr(other: ZoneAllocator_pair_const_pair_i32_i8_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_2399 {
    #[inline]
    pub unsafe fn new_d9e9(other: ZoneAllocator_4e02) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0173 {
    #[inline]
    pub unsafe fn new_e002(other: ZoneAllocator_5891) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_df1e {
    #[inline]
    pub unsafe fn new_pair_const_u32_i32(other: ZoneAllocator_pair_const_u32_i32) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0f63 {
    #[inline]
    pub unsafe fn new_53c5(other: ZoneAllocator_d443) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_525c {
    #[inline]
    pub unsafe fn new_e0c4(other: ZoneAllocator_a316) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_f182 {
    #[inline]
    pub unsafe fn new_pair_const_u32_State(other: ZoneAllocator_pair_const_u32_State) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_2bc3 {
    #[inline]
    pub unsafe fn new_pair_const_u32_VirtualObject_ptr(other: ZoneAllocator_pair_const_u32_VirtualObject_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_274d {
    #[inline]
    pub unsafe fn new_21bc(other: ZoneAllocator_da50) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_515b {
    #[inline]
    pub unsafe fn new_b20f(other: ZoneAllocator_3298) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0cab {
    #[inline]
    pub unsafe fn new_84ba(other: ZoneAllocator_747b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_aefe {
    #[inline]
    pub unsafe fn new_34be(other: ZoneAllocator_85a7) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3337 {
    #[inline]
    pub unsafe fn new_e002(other: ZoneAllocator_f9ef) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8704 {
    #[inline]
    pub unsafe fn new_pair_const_Node_ptr_bool(other: ZoneAllocator_pair_const_Node_ptr_bool) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_ae93 {
    #[inline]
    pub unsafe fn new_pair_const_Node_ptr_i32(other: ZoneAllocator_pair_const_Node_ptr_i32) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_a509 {
    #[inline]
    pub unsafe fn new_81e4(other: ZoneAllocator_e4eb) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_e0b6 {
    #[inline]
    pub unsafe fn new_c88f(other: ZoneAllocator_5c1b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_ba29 {
    #[inline]
    pub unsafe fn new_b054(other: ZoneAllocator_292a) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_1336 {
    #[inline]
    pub unsafe fn new_3bb7(other: ZoneAllocator_6a00) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0e17 {
    #[inline]
    pub unsafe fn new_82f5(other: ZoneAllocator_0afe) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_5ae6 {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_PackNode_ptr(other: ZoneAllocator_pair_const_OpIndex_PackNode_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_253a {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_BaseData(
        other: internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f,
    ) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_55b9 {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_ValueType(other: ZoneAllocator_pair_const_OpIndex_ValueType) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_c6e0 {
    #[inline]
    pub unsafe fn new_c88d(other: ZoneAllocator_2d93) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a8ec {
    #[inline]
    pub unsafe fn new_133d(other: ZoneAllocator_3b55) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4953 {
    #[inline]
    pub unsafe fn new_Handle_Module(other: ZoneAllocator_Handle_Module) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_e91a {
    #[inline]
    pub unsafe fn new_Handle_String_(other: ZoneAllocator_Handle_String_) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4418 {
    #[inline]
    pub unsafe fn new_Tagged_SourceTextModule(other: ZoneAllocator_Tagged_SourceTextModule) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_81f0 {
    #[inline]
    pub unsafe fn new_Node_ptr(other: ZoneAllocator_Node_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_b728 {
    #[inline]
    pub unsafe fn new_OpIndex(other: ZoneAllocator_OpIndex) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_81c7 {
    #[inline]
    pub unsafe fn new_InlinedAllocation_ptr(other: ZoneAllocator_InlinedAllocation_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator___list_node_u32_void_ptr {
    #[inline]
    pub unsafe fn new_u32(other: ZoneAllocator_u32) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___list_node_Bracket_void_ptr {
    #[inline]
    pub unsafe fn new_Bracket(other: ZoneAllocator_Bracket) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_038c {
    #[inline]
    pub unsafe fn new_BytecodeLabel(other: ZoneAllocator_BytecodeLabel) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn new_BFEntry(other: ZoneAllocator_BFEntry) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4b8b {
    #[inline]
    pub unsafe fn new_Lookaround_ptr(other: ZoneAllocator_Lookaround_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_1edb {
    #[inline]
    pub unsafe fn new_const_AstModuleRequest_ptr(other: ZoneAllocator_const_AstModuleRequest_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_1476 {
    #[inline]
    pub unsafe fn new_const_Block_ptr(other: ZoneAllocator_const_Block_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn new_i32(other: ZoneIntAllocator) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4ce1 {
    #[inline]
    pub unsafe fn new_4ba2(other: ZoneAllocator_5c3c) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_d8d9 {
    #[inline]
    pub unsafe fn new_11e4(other: ZoneAllocator_dcaa) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_59d4 {
    #[inline]
    pub unsafe fn new_75dc(other: ZoneAllocator_523c) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8355 {
    #[inline]
    pub unsafe fn new_pair_const_f64_u32(other: ZoneAllocator_pair_const_f64_u32) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4b8e {
    #[inline]
    pub unsafe fn new_pair_const_i32_OsrScopeState(other: ZoneAllocator_pair_const_i32_OsrScopeState) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_5546 {
    #[inline]
    pub unsafe fn new_pair_const_i32_i32(other: ZoneAllocator_pair_const_i32_i32) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8638 {
    #[inline]
    pub unsafe fn new_b6b4(other: ZoneAllocator_6874) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6ca4 {
    #[inline]
    pub unsafe fn new_pair_const_i32_BasicBlock_ptr(other: ZoneAllocator_pair_const_i32_BasicBlock_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_17ba {
    #[inline]
    pub unsafe fn new_pair_const_i32_Environment_ptr(other: ZoneAllocator_pair_const_i32_Environment_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_fc4c {
    #[inline]
    pub unsafe fn new_08be(other: ZoneAllocator_04bd) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3cfb {
    #[inline]
    pub unsafe fn new_378a(other: ZoneAllocator_d02e) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3a8c {
    #[inline]
    pub unsafe fn new_pair_const_i32_PhiMapValue_ptr(other: ZoneAllocator_pair_const_i32_PhiMapValue_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_ad02 {
    #[inline]
    pub unsafe fn new_pair_const_i32_ContextScopeInfo(other: ZoneAllocator_pair_const_i32_ContextScopeInfo) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_12b7 {
    #[inline]
    pub unsafe fn new_pair_const_i32_Int32Constant_ptr(other: ZoneAllocator_pair_const_i32_Int32Constant_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_2701 {
    #[inline]
    pub unsafe fn new_pair_const_i32_SmiConstant_ptr(other: ZoneAllocator_pair_const_i32_SmiConstant_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_1728 {
    #[inline]
    pub unsafe fn new_a3f1(other: ZoneAllocator_a1d1) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_9b06 {
    #[inline]
    pub unsafe fn new_7aed(other: ZoneAllocator_808d) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_17cb {
    #[inline]
    pub unsafe fn new_d57b(other: ZoneAllocator_5776) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a8b5 {
    #[inline]
    pub unsafe fn new_913a(other: ZoneAllocator_f01c) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_1244 {
    #[inline]
    pub unsafe fn new_591c(other: ZoneAllocator_cd4e) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_d94b {
    #[inline]
    pub unsafe fn new_2eb3(other: ZoneAllocator_e599) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8cb1 {
    #[inline]
    pub unsafe fn new_pair_const_u32_bool(other: ZoneAllocator_pair_const_u32_bool) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7cd5 {
    #[inline]
    pub unsafe fn new_654e(other: ZoneAllocator_a91e) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_5365 {
    #[inline]
    pub unsafe fn new_f246(other: ZoneAllocator_8b99) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_87f0 {
    #[inline]
    pub unsafe fn new_0521(other: ZoneAllocator_47cc) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7cbc {
    #[inline]
    pub unsafe fn new_3b66(other: ZoneAllocator_70a8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a354 {
    #[inline]
    pub unsafe fn new_pair_const_u32_MovableLabel(other: ZoneAllocator_pair_const_u32_MovableLabel) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_2295 {
    #[inline]
    pub unsafe fn new_ec21(other: ZoneAllocator_94c0) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0613 {
    #[inline]
    pub unsafe fn new_f2df(other: ZoneAllocator_5099) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_ab43 {
    #[inline]
    pub unsafe fn new_01fc(other: ZoneAllocator_9c54) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2195 {
    #[inline]
    pub unsafe fn new_8abc(other: ZoneAllocator_9f78) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_03ef {
    #[inline]
    pub unsafe fn new_a503(other: ZoneAllocator_8e0b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_ba33 {
    #[inline]
    pub unsafe fn new_pair_const_Tagged_Smi_u32(other: ZoneAllocator_pair_const_Tagged_Smi_u32) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_4fd5 {
    #[inline]
    pub unsafe fn new_6c23(other: ZoneAllocator_70c4) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_9220 {
    #[inline]
    pub unsafe fn new_pair_const_MoveKey_Dummy(other: ZoneAllocator_pair_const_MoveKey_Dummy) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_6e49 {
    #[inline]
    pub unsafe fn new_pair_const_MoveKey_usize(other: ZoneAllocator_pair_const_MoveKey_usize) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_c624 {
    #[inline]
    pub unsafe fn new_9826(other: ZoneAllocator_6b34) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2d08 {
    #[inline]
    pub unsafe fn new_8a00(other: ZoneAllocator_415e) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a2f2 {
    #[inline]
    pub unsafe fn new_af06(other: ZoneAllocator_4765) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_26f9 {
    #[inline]
    pub unsafe fn new_1830(other: ZoneAllocator_fa75) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8980 {
    #[inline]
    pub unsafe fn new_8253(other: ZoneAllocator_c355) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_00b9 {
    #[inline]
    pub unsafe fn new_ba01(other: ZoneAllocator_62fd) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_256d {
    #[inline]
    pub unsafe fn new_fb12(other: internal_ZoneAllocator_92e6_e92e6) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_92ec {
    #[inline]
    pub unsafe fn new_2014(other: ZoneAllocator_d349) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_db9e {
    #[inline]
    pub unsafe fn new_ba3d(other: ZoneAllocator_e4eb) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_1c10 {
    #[inline]
    pub unsafe fn new_pair_const_Node_ptr_FieldInfo(
        other: internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d,
    ) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_c3c9 {
    #[inline]
    pub unsafe fn new_pair_const_Node_ptr_FieldInfo(
        other: internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd,
    ) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_beba {
    #[inline]
    pub unsafe fn new_9feb(other: ZoneAllocator_8e04) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7f93 {
    #[inline]
    pub unsafe fn new_c90a(other: ZoneAllocator_eaf6) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2d17 {
    #[inline]
    pub unsafe fn new_a428(other: ZoneAllocator_3cb0) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_9d6e {
    #[inline]
    pub unsafe fn new_0965(other: ZoneAllocator_8e37) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3144 {
    #[inline]
    pub unsafe fn new_3228(other: ZoneAllocator_6d3c) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a285 {
    #[inline]
    pub unsafe fn new_5e6d(other: ZoneAllocator_ff56) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_485c {
    #[inline]
    pub unsafe fn new_4c79(other: ZoneAllocator_e7ae) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_bec2 {
    #[inline]
    pub unsafe fn new_e365(other: ZoneAllocator_b844) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6299 {
    #[inline]
    pub unsafe fn new_pair_const_Variable_Node_ptr(other: ZoneAllocator_pair_const_Variable_Node_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_852a {
    #[inline]
    pub unsafe fn new_pair_const_OpIndex_usize(other: ZoneAllocator_pair_const_OpIndex_usize) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_0b7b {
    #[inline]
    pub unsafe fn new_9dc8(other: ZoneAllocator_399b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7adc {
    #[inline]
    pub unsafe fn new_b4b2(other: ZoneAllocator_039b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_bf20 {
    #[inline]
    pub unsafe fn new_pair_const_ValueNode_ptr_Range(other: ZoneAllocator_pair_const_ValueNode_ptr_Range) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_2b9a {
    #[inline]
    pub unsafe fn new_95e6(other: ZoneAllocator_6a40) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_a2fb {
    #[inline]
    pub unsafe fn new_tuple_ValueNode_ptr_i32(other: ZoneAllocator_tuple_ValueNode_ptr_i32) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator___tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn new_u32(other: ZoneAllocator_u32) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_c082 {
    #[inline]
    pub unsafe fn new_Handle_SourceTextModule(other: ZoneAllocator_Handle_SourceTextModule) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator___tree_node_Impl_ptr_void_ptr {
    #[inline]
    pub unsafe fn new_Impl_ptr(other: ZoneAllocator_Impl_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_ddaf {
    #[inline]
    pub unsafe fn new_InstructionOperand(other: ZoneAllocator_InstructionOperand) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___tree_node_Candidate_void_ptr {
    #[inline]
    pub unsafe fn new_Candidate(other: ZoneAllocator_Candidate) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_eed1 {
    #[inline]
    pub unsafe fn new_LiveRange_ptr(other: ZoneAllocator_LiveRange_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr(other: ZoneAllocator_Node_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___tree_node_RpoNumber_void_ptr {
    #[inline]
    pub unsafe fn new_RpoNumber(other: ZoneAllocator_RpoNumber) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator___tree_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn new_OpIndex(other: ZoneAllocator_OpIndex) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4781 {
    #[inline]
    pub unsafe fn new_StoreLoadInfo_StoreOp(other: ZoneAllocator_StoreLoadInfo_StoreOp) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_4ad9 {
    #[inline]
    pub unsafe fn new_InlinedAllocation_ptr(other: ZoneAllocator_InlinedAllocation_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator___tree_node_PropertyKey_void_ptr {
    #[inline]
    pub unsafe fn new_PropertyKey(other: ZoneAllocator_PropertyKey) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_b107 {
    #[inline]
    pub unsafe fn new_ValueNode_ptr(other: ZoneAllocator_ValueNode_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7e77 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6557 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_u32_u32 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_AstRawString_ptr_i32 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3628 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_355f {
    #[inline]
    pub unsafe fn new_d950(other: ZoneAllocator_ed19) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6e76 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_AllocateOp_ptr_u32 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2b35 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_93c7 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_9377 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_OpIndex_BlockIndex {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
    #[inline]
    pub unsafe fn new_2d3b(other: ZoneAllocator_7a37) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_5e4d {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_9cbb {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6244 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3338 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_e75c {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_4cc7 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_ObjectField_Key {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_Block_ptr_BlockPhis {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_7189 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_941c {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_5449 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_de54 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_eebc {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_1b93 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2516 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_f68d {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_Phi_ptr_Phi_ptr {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_pair_const_ValueNode_ptr_isize {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_40c4 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_3672 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_usize_ptr {
    #[inline]
    pub unsafe fn new_usize(other: ZoneAllocator_usize) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn new_DeoptimizationLiteral(other: ZoneAllocator_DeoptimizationLiteral) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_7468 {
    #[inline]
    pub unsafe fn new_e5ec(other: ZoneAllocator_824f) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_Handle_TrustedObject_ptr {
    #[inline]
    pub unsafe fn new_Handle_TrustedObject(other: ZoneAllocator_Handle_TrustedObject) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_CompressedEntry_ptr {
    #[inline]
    pub unsafe fn new_CompressedEntry(other: ZoneAllocator_CompressedEntry) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new_BasicBlock_ptr(other: internal_ZoneAllocator_BasicBlock_ptr_501fb) -> Self {
        Self::new(other.zone())
    }
}

impl ZoneAllocator_LoopStackEntry_ptr {
    #[inline]
    pub unsafe fn new_LoopStackEntry(other: ZoneAllocator_LoopStackEntry) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_ExceptionHandler_ptr {
    #[inline]
    pub unsafe fn new_ExceptionHandler(other: ZoneAllocator_ExceptionHandler) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_IteratorsStates_ptr {
    #[inline]
    pub unsafe fn new_IteratorsStates(other: ZoneAllocator_IteratorsStates) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_DFSStackEntry_ptr {
    #[inline]
    pub unsafe fn new_DFSStackEntry(other: ZoneAllocator_DFSStackEntry) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_DeoptimizationExit_ptr_ptr {
    #[inline]
    pub unsafe fn new_DeoptimizationExit_ptr(other: ZoneAllocator_DeoptimizationExit_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl internal_ZoneAllocator_NodeState_ptr_a1832 {
    #[inline]
    pub unsafe fn new_NodeState(other: internal_ZoneAllocator_NodeState_51e5d) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_NodeState_ptr_eda96 {
    #[inline]
    pub unsafe fn new_NodeState(other: internal_ZoneAllocator_NodeState_eceb2) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr(other: ZoneAllocator_Node_ptr) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_NodeState_ptr_1f5d4 {
    #[inline]
    pub unsafe fn new_NodeState(other: internal_ZoneAllocator_NodeState_8067a) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_RpoNumber_ptr {
    #[inline]
    pub unsafe fn new_RpoNumber(other: ZoneAllocator_RpoNumber) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_OpIndex(other: ZoneAllocator_OpIndex) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn new___hash_node_OpIndex_void_ptr(other: ZoneAllocator___hash_node_OpIndex_void_ptr) -> Self {
        Self::new(other.zone())
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_f74eb {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_83ced) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_ed886 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_f8425) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_d14e3 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_3ff5d) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_83857 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_e5487) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_58abb {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_7d3bd) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_f5f0a {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_baff9) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_e48c2 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_46821) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_66755 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_47d44) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_38fea {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_1456b) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_1e1ee {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_3346e) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_SnapshotData_ptr_9e8ac {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_ZoneAllocator_SnapshotData_7338b) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_2552 {
    #[inline]
    pub unsafe fn new_2050(other: ZoneAllocator_bb1f) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_24ec {
    #[inline]
    pub unsafe fn new_6daf(other: ZoneAllocator_2eb6) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_d415 {
    #[inline]
    pub unsafe fn new_736f(other: ZoneAllocator_190c) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_6d49 {
    #[inline]
    pub unsafe fn new_8c61(other: ZoneAllocator_0392) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_47ce {
    #[inline]
    pub unsafe fn new_5b2c(other: ZoneAllocator_8d8e) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8c0e {
    #[inline]
    pub unsafe fn new_2cec(other: ZoneAllocator_0fba) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_cf31 {
    #[inline]
    pub unsafe fn new_4ef0(other: ZoneAllocator_5ca6) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_0606 {
    #[inline]
    pub unsafe fn new_8365(other: ZoneAllocator_f384) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8a5e {
    #[inline]
    pub unsafe fn new_b865(other: ZoneAllocator_5a78) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_8b9d {
    #[inline]
    pub unsafe fn new_7aa7(other: ZoneAllocator_dcd0) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_086d {
    #[inline]
    pub unsafe fn new_1ef5(other: ZoneAllocator_e674) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_V_None_ {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_RegisterInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new_RegisterInfo_ptr(other: ZoneAllocator_RegisterInfo_ptr) -> Self { Self::new(other.zone()) }
}

impl internal_ZoneAllocator_BasicBlock_ptr_34ff7 {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_LoopEffects_ptr_ptr {
    #[inline]
    pub unsafe fn new_LoopEffects_ptr(other: ZoneAllocator_LoopEffects_ptr) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_HandlerTableEntry_ptr {
    #[inline]
    pub unsafe fn new_HandlerTableEntry(other: ZoneAllocator_HandlerTableEntry) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_Phi_ptr {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_ValueNode_ptr {
    #[inline]
    pub unsafe fn new_i8(other: ZoneAllocator_i8) -> Self { Self::new(other.zone()) }
}

impl ZoneAllocator_RangeUseCount {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount {
        Zone::AllocateArray_RangeUseCount_ec6f((*this).zone_, length)
    }
}

impl ZoneAllocator_AlignedType_4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut AlignedType_4 {
        Zone::AllocateArray_AlignedType_4_c213((*this).zone_, length)
    }
}

impl ZoneAllocator_AlignedType_8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut AlignedType_8 {
        Zone::AllocateArray_AlignedType_8_fbda((*this).zone_, length)
    }
}

impl ZoneBoolAllocator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut bool {
        Zone::AllocateArray_bool_bool_array((*this).zone_, length)
    }
}

impl ZoneAllocator_const_Simd128ShuffleOp_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *const Simd128ShuffleOp {
        Zone::AllocateArray_e7a7((*this).zone_, length)
    }
}

impl ZoneAllocator_i32_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut i32 {
        Zone::AllocateArray_i32_ptr_i32_ptr_array((*this).zone_, length)
    }
}

impl ZoneIntAllocator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut i32 {
        Zone::AllocateArray_i32_i32_array((*this).zone_, length)
    }
}

impl ZoneAllocator_fa7f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __forward_list_node_399f {
        Zone::AllocateArray_8ca4((*this).zone_, length)
    }
}

impl ZoneAllocator_bcd9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __forward_list_node_564b {
        Zone::AllocateArray_b8d8((*this).zone_, length)
    }
}

impl ZoneAllocator_8810 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_6e05 {
        Zone::AllocateArray_65d6((*this).zone_, length)
    }
}

impl ZoneAllocator_a6c9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_const_Operation_ptr_void_ptr {
        Zone::AllocateArray_ae04((*this).zone_, length)
    }
}

impl ZoneAllocator_c89d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_c253 {
        Zone::AllocateArray_55ba((*this).zone_, length)
    }
}

impl ZoneAllocator_b70a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_e6c1 {
        Zone::AllocateArray_3131((*this).zone_, length)
    }
}

impl ZoneAllocator_c608 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_4d2b {
        Zone::AllocateArray_77c9((*this).zone_, length)
    }
}

impl ZoneAllocator_3a77 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_8e58 {
        Zone::AllocateArray_eb70((*this).zone_, length)
    }
}

impl ZoneAllocator_0488 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_9eb7 {
        Zone::AllocateArray_201f((*this).zone_, length)
    }
}

impl ZoneAllocator_8f5f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_b561 {
        Zone::AllocateArray_1f9c((*this).zone_, length)
    }
}

impl ZoneAllocator_f9a1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_0b1f {
        Zone::AllocateArray_4e98((*this).zone_, length)
    }
}

impl ZoneAllocator_dc5d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_baea {
        Zone::AllocateArray_7611((*this).zone_, length)
    }
}

impl ZoneAllocator_5341 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_9076 {
        Zone::AllocateArray_036f((*this).zone_, length)
    }
}

impl ZoneAllocator_430f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_7449 {
        Zone::AllocateArray_f4c9((*this).zone_, length)
    }
}

impl ZoneAllocator_e4fe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_3796 {
        Zone::AllocateArray_e489((*this).zone_, length)
    }
}

impl ZoneAllocator_8b22 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_d8d5 {
        Zone::internal_AllocateArray_d1fe_usize_115_dd1fe((*this).zone_, length)
    }
}

impl ZoneAllocator_be4c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_b983 {
        Zone::AllocateArray_a383((*this).zone_, length)
    }
}

impl ZoneAllocator_2a6a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_037c {
        Zone::AllocateArray_abfd((*this).zone_, length)
    }
}

impl ZoneAllocator_9d05 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_dcad {
        Zone::AllocateArray_39ac((*this).zone_, length)
    }
}

impl ZoneAllocator_2114 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_4a64 {
        Zone::AllocateArray_104f((*this).zone_, length)
    }
}

impl ZoneAllocator_0d47 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_e137 {
        Zone::AllocateArray_7b5f((*this).zone_, length)
    }
}

impl ZoneAllocator_65ab {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_7afb {
        Zone::AllocateArray_75c8((*this).zone_, length)
    }
}

impl ZoneAllocator_41ea {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_8ce2 {
        Zone::AllocateArray_55d3((*this).zone_, length)
    }
}

impl ZoneAllocator_1196 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_922c {
        Zone::AllocateArray_f6ee((*this).zone_, length)
    }
}

impl ZoneAllocator_722a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_d966 {
        Zone::AllocateArray_9e0c((*this).zone_, length)
    }
}

impl ZoneAllocator_19d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_40ef {
        Zone::AllocateArray_d89d((*this).zone_, length)
    }
}

impl ZoneAllocator_3017 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_139e {
        Zone::AllocateArray_db7e((*this).zone_, length)
    }
}

impl ZoneAllocator_e04b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_1ab5 {
        Zone::AllocateArray_fb27((*this).zone_, length)
    }
}

impl ZoneAllocator_0153 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_e151 {
        Zone::AllocateArray_6fdd((*this).zone_, length)
    }
}

impl ZoneAllocator_6b57 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_f43b {
        Zone::AllocateArray_935b((*this).zone_, length)
    }
}

impl ZoneAllocator_f300 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_3a4a {
        Zone::AllocateArray_5e92((*this).zone_, length)
    }
}

impl ZoneAllocator_6b99 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_f869 {
        Zone::AllocateArray_f7de((*this).zone_, length)
    }
}

impl ZoneAllocator_0bbb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_2d10 {
        Zone::AllocateArray_8e21((*this).zone_, length)
    }
}

impl ZoneAllocator_1438 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_eacd {
        Zone::AllocateArray_eeb5((*this).zone_, length)
    }
}

impl ZoneAllocator_93a8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_099e {
        Zone::AllocateArray_43ed((*this).zone_, length)
    }
}

impl ZoneAllocator_7a37 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_604b {
        Zone::AllocateArray_15c4((*this).zone_, length)
    }
}

impl ZoneAllocator_f7c7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_63f1 {
        Zone::AllocateArray_c5cc((*this).zone_, length)
    }
}

impl ZoneAllocator_3c33 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_4776 {
        Zone::AllocateArray_4924((*this).zone_, length)
    }
}

impl ZoneAllocator_1e7d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_b6b4 {
        Zone::internal_AllocateArray_732f_usize_115_3732f((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_92e6_892e6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_7906 {
        Zone::AllocateArray_454c((*this).zone_, length)
    }
}

impl ZoneAllocator_b033 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_Handle_Module_void_ptr {
        Zone::AllocateArray_11d8((*this).zone_, length)
    }
}

impl ZoneAllocator_25e1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_Handle_String__void_ptr {
        Zone::AllocateArray_7752((*this).zone_, length)
    }
}

impl ZoneAllocator_fbb9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_Tagged_SourceTextModule_void_ptr {
        Zone::AllocateArray_4535((*this).zone_, length)
    }
}

impl ZoneAllocator___hash_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_Node_ptr_void_ptr {
        Zone::AllocateArray_6a07((*this).zone_, length)
    }
}

impl ZoneAllocator___hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_OpIndex_void_ptr {
        Zone::AllocateArray_1624((*this).zone_, length)
    }
}

impl ZoneAllocator_a534 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node_InlinedAllocation_ptr_void_ptr {
        Zone::AllocateArray_a72f((*this).zone_, length)
    }
}

impl ZoneAllocator_921c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_c997 {
        Zone::AllocateArray_462c((*this).zone_, length)
    }
}

impl ZoneAllocator_998f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_1d6a {
        Zone::AllocateArray_0e26((*this).zone_, length)
    }
}

impl ZoneAllocator_5b98 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_3e5e {
        Zone::AllocateArray_3798((*this).zone_, length)
    }
}

impl ZoneAllocator_d039 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_3e37 {
        Zone::AllocateArray_1ecf((*this).zone_, length)
    }
}

impl ZoneAllocator_b567 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_2aa0 {
        Zone::internal_AllocateArray_732f_usize_115_1732f((*this).zone_, length)
    }
}

impl ZoneAllocator_0881 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_1402 {
        Zone::AllocateArray_9516((*this).zone_, length)
    }
}

impl ZoneAllocator_e9c6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_9321 {
        Zone::AllocateArray_09bc((*this).zone_, length)
    }
}

impl ZoneAllocator_6326 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_00db {
        Zone::AllocateArray_f1ce((*this).zone_, length)
    }
}

impl ZoneAllocator_1929 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_8480 {
        Zone::AllocateArray_fd3c((*this).zone_, length)
    }
}

impl ZoneAllocator_45d3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_240e {
        Zone::AllocateArray_38f4((*this).zone_, length)
    }
}

impl ZoneAllocator_0910 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_972f {
        Zone::AllocateArray_bc84((*this).zone_, length)
    }
}

impl ZoneAllocator_853c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_4707 {
        Zone::AllocateArray_dc7b((*this).zone_, length)
    }
}

impl ZoneAllocator_c0dd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_343e {
        Zone::AllocateArray_bc9d((*this).zone_, length)
    }
}

impl ZoneAllocator_69a2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_c8a3 {
        Zone::AllocateArray_a2c7((*this).zone_, length)
    }
}

impl ZoneAllocator_4e5c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_d69b {
        Zone::AllocateArray_12d8((*this).zone_, length)
    }
}

impl ZoneAllocator_529e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_b990 {
        Zone::AllocateArray_ddcf((*this).zone_, length)
    }
}

impl ZoneAllocator_2399 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_3cb5 {
        Zone::AllocateArray_dc9e((*this).zone_, length)
    }
}

impl ZoneAllocator_0173 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_83ab {
        Zone::AllocateArray_cc0c((*this).zone_, length)
    }
}

impl ZoneAllocator_df1e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_8948 {
        Zone::AllocateArray_5b18((*this).zone_, length)
    }
}

impl ZoneAllocator_0f63 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_32de {
        Zone::AllocateArray_d28e((*this).zone_, length)
    }
}

impl ZoneAllocator_525c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_920d {
        Zone::AllocateArray_7997((*this).zone_, length)
    }
}

impl ZoneAllocator_f182 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_48e7 {
        Zone::AllocateArray_1ac0((*this).zone_, length)
    }
}

impl ZoneAllocator_2bc3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_d7d3 {
        Zone::AllocateArray_8836((*this).zone_, length)
    }
}

impl ZoneAllocator_274d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_7c32 {
        Zone::AllocateArray_a782((*this).zone_, length)
    }
}

impl ZoneAllocator_515b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_a8e8 {
        Zone::AllocateArray_ec63((*this).zone_, length)
    }
}

impl ZoneAllocator_0cab {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_c9f8 {
        Zone::AllocateArray_7615((*this).zone_, length)
    }
}

impl ZoneAllocator_aefe {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_fdff {
        Zone::AllocateArray_3606((*this).zone_, length)
    }
}

impl ZoneAllocator_3337 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_6e17 {
        Zone::AllocateArray_b709((*this).zone_, length)
    }
}

impl ZoneAllocator_8704 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_1fcb {
        Zone::AllocateArray_e930((*this).zone_, length)
    }
}

impl ZoneAllocator_ae93 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_624e {
        Zone::AllocateArray_716c((*this).zone_, length)
    }
}

impl ZoneAllocator_a509 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_4c23 {
        Zone::AllocateArray_0db4((*this).zone_, length)
    }
}

impl ZoneAllocator_e0b6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_23a4 {
        Zone::AllocateArray_b0dc((*this).zone_, length)
    }
}

impl ZoneAllocator_ba29 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_6dec {
        Zone::AllocateArray_634c((*this).zone_, length)
    }
}

impl ZoneAllocator_1336 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_b91b {
        Zone::AllocateArray_1226((*this).zone_, length)
    }
}

impl ZoneAllocator_0e17 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_216b {
        Zone::AllocateArray_401e((*this).zone_, length)
    }
}

impl ZoneAllocator_5ae6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_d89f {
        Zone::AllocateArray_b73f((*this).zone_, length)
    }
}

impl ZoneAllocator_253a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_11ab {
        Zone::AllocateArray_5919((*this).zone_, length)
    }
}

impl ZoneAllocator_55b9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_b8d3 {
        Zone::AllocateArray_15f5((*this).zone_, length)
    }
}

impl ZoneAllocator_c6e0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_8d79 {
        Zone::AllocateArray_5fca((*this).zone_, length)
    }
}

impl ZoneAllocator_a8ec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_bb67 {
        Zone::AllocateArray_390c((*this).zone_, length)
    }
}

impl ZoneAllocator_4953 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_40d4 {
        Zone::AllocateArray_94eb((*this).zone_, length)
    }
}

impl ZoneAllocator_e91a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_1206 {
        Zone::AllocateArray_3ee8((*this).zone_, length)
    }
}

impl ZoneAllocator_4418 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_f731 {
        Zone::AllocateArray_49ec((*this).zone_, length)
    }
}

impl ZoneAllocator_81f0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_4974 {
        Zone::internal_AllocateArray_043e_usize_115_5043e((*this).zone_, length)
    }
}

impl ZoneAllocator_b728 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
        Zone::AllocateArray_7288((*this).zone_, length)
    }
}

impl ZoneAllocator_81c7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut __hash_node_base_4107 {
        Zone::AllocateArray_4ddb((*this).zone_, length)
    }
}

impl ZoneAllocator___list_node_u32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node_u32_void_ptr {
        Zone::AllocateArray_021a((*this).zone_, length)
    }
}

impl ZoneAllocator___list_node_Bracket_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node_Bracket_void_ptr {
        Zone::AllocateArray_3a4d((*this).zone_, length)
    }
}

impl ZoneAllocator_038c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node_BytecodeLabel_void_ptr {
        Zone::AllocateArray_7fae((*this).zone_, length)
    }
}

impl ZoneAllocator___list_node_BFEntry_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node_BFEntry_void_ptr {
        Zone::AllocateArray_7cba((*this).zone_, length)
    }
}

impl ZoneAllocator_4b8b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node_Lookaround_ptr_void_ptr {
        Zone::AllocateArray_4a39((*this).zone_, length)
    }
}

impl ZoneAllocator_1edb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_3144 {
        Zone::AllocateArray_280b((*this).zone_, length)
    }
}

impl ZoneAllocator_1476 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_const_Block_ptr_void_ptr {
        Zone::AllocateArray_aeee((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_i32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_i32_void_ptr {
        Zone::AllocateArray_a616((*this).zone_, length)
    }
}

impl ZoneAllocator_4ce1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_c9a1 {
        Zone::AllocateArray_30db((*this).zone_, length)
    }
}

impl ZoneAllocator_d8d9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_b6f5 {
        Zone::AllocateArray_7deb((*this).zone_, length)
    }
}

impl ZoneAllocator_59d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_a337 {
        Zone::AllocateArray_eafe((*this).zone_, length)
    }
}

impl ZoneAllocator_8355 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node___value_type_f64_u32_void_ptr {
        Zone::AllocateArray_fc4d((*this).zone_, length)
    }
}

impl ZoneAllocator_4b8e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_53ab {
        Zone::AllocateArray_a24b((*this).zone_, length)
    }
}

impl ZoneAllocator_5546 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node___value_type_i32_i32_void_ptr {
        Zone::AllocateArray_3d4d((*this).zone_, length)
    }
}

impl ZoneAllocator_8638 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_59ea {
        Zone::AllocateArray_2117((*this).zone_, length)
    }
}

impl ZoneAllocator_6ca4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_ebeb {
        Zone::AllocateArray_b284((*this).zone_, length)
    }
}

impl ZoneAllocator_17ba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_b798 {
        Zone::AllocateArray_0b82((*this).zone_, length)
    }
}

impl ZoneAllocator_fc4c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_3004 {
        Zone::AllocateArray_df7c((*this).zone_, length)
    }
}

impl ZoneAllocator_3cfb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_d1ff {
        Zone::AllocateArray_5f0d((*this).zone_, length)
    }
}

impl ZoneAllocator_3a8c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_48d6 {
        Zone::AllocateArray_ead8((*this).zone_, length)
    }
}

impl ZoneAllocator_ad02 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_732c {
        Zone::AllocateArray_35e8((*this).zone_, length)
    }
}

impl ZoneAllocator_12b7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_5666 {
        Zone::AllocateArray_ec06((*this).zone_, length)
    }
}

impl ZoneAllocator_2701 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_24fd {
        Zone::AllocateArray_9c2f((*this).zone_, length)
    }
}

impl ZoneAllocator_1728 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_8be6 {
        Zone::AllocateArray_7b8a((*this).zone_, length)
    }
}

impl ZoneAllocator_9b06 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_4ae9 {
        Zone::AllocateArray_2aae((*this).zone_, length)
    }
}

impl ZoneAllocator_17cb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_5333 {
        Zone::AllocateArray_20c3((*this).zone_, length)
    }
}

impl ZoneAllocator_a8b5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_6ae1 {
        Zone::AllocateArray_930f((*this).zone_, length)
    }
}

impl ZoneAllocator_1244 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_a56f {
        Zone::AllocateArray_707a((*this).zone_, length)
    }
}

impl ZoneAllocator_d94b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_73e4 {
        Zone::AllocateArray_9b9b((*this).zone_, length)
    }
}

impl ZoneAllocator_8cb1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node___value_type_u32_bool_void_ptr {
        Zone::AllocateArray_f199((*this).zone_, length)
    }
}

impl ZoneAllocator_7cd5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_ae1d {
        Zone::AllocateArray_3411((*this).zone_, length)
    }
}

impl ZoneAllocator_5365 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_3baf {
        Zone::AllocateArray_068f((*this).zone_, length)
    }
}

impl ZoneAllocator_87f0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_6d9e {
        Zone::AllocateArray_b6c9((*this).zone_, length)
    }
}

impl ZoneAllocator_7cbc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_36ca {
        Zone::AllocateArray_0531((*this).zone_, length)
    }
}

impl ZoneAllocator_a354 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_97ae {
        Zone::AllocateArray_d06e((*this).zone_, length)
    }
}

impl ZoneAllocator_2295 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_bafa {
        Zone::AllocateArray_efbd((*this).zone_, length)
    }
}

impl ZoneAllocator_0613 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_117c {
        Zone::AllocateArray_b750((*this).zone_, length)
    }
}

impl ZoneAllocator_ab43 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_6270 {
        Zone::AllocateArray_9949((*this).zone_, length)
    }
}

impl ZoneAllocator_2195 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_5033 {
        Zone::AllocateArray_bd44((*this).zone_, length)
    }
}

impl ZoneAllocator_03ef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_44d3 {
        Zone::AllocateArray_5185((*this).zone_, length)
    }
}

impl ZoneAllocator_ba33 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_954c {
        Zone::AllocateArray_82d1((*this).zone_, length)
    }
}

impl ZoneAllocator_4fd5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_3bdf {
        Zone::AllocateArray_788e((*this).zone_, length)
    }
}

impl ZoneAllocator_9220 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_ba8e {
        Zone::AllocateArray_ba99((*this).zone_, length)
    }
}

impl ZoneAllocator_6e49 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_5e68 {
        Zone::AllocateArray_af7e((*this).zone_, length)
    }
}

impl ZoneAllocator_c624 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_a021 {
        Zone::AllocateArray_e642((*this).zone_, length)
    }
}

impl ZoneAllocator_2d08 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_47e4 {
        Zone::AllocateArray_0e1f((*this).zone_, length)
    }
}

impl ZoneAllocator_a2f2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_2807 {
        Zone::AllocateArray_76cf((*this).zone_, length)
    }
}

impl ZoneAllocator_26f9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_d1cc {
        Zone::AllocateArray_3f3c((*this).zone_, length)
    }
}

impl ZoneAllocator_8980 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_2cbb {
        Zone::AllocateArray_6a6e((*this).zone_, length)
    }
}

impl ZoneAllocator_00b9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_084e {
        Zone::AllocateArray_3cfd((*this).zone_, length)
    }
}

impl ZoneAllocator_256d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_384f {
        Zone::AllocateArray_786a((*this).zone_, length)
    }
}

impl ZoneAllocator_92ec {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_967c {
        Zone::AllocateArray_dfce((*this).zone_, length)
    }
}

impl ZoneAllocator_db9e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_685b {
        Zone::AllocateArray_f96b((*this).zone_, length)
    }
}

impl ZoneAllocator_1c10 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_00c2 {
        Zone::AllocateArray_adf0((*this).zone_, length)
    }
}

impl ZoneAllocator_c3c9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_f711 {
        Zone::AllocateArray_ed2c((*this).zone_, length)
    }
}

impl ZoneAllocator_beba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_e44b {
        Zone::AllocateArray_38e1((*this).zone_, length)
    }
}

impl ZoneAllocator_7f93 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_47d6 {
        Zone::AllocateArray_fbf3((*this).zone_, length)
    }
}

impl ZoneAllocator_2d17 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_d317 {
        Zone::AllocateArray_33ac((*this).zone_, length)
    }
}

impl ZoneAllocator_9d6e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_d506 {
        Zone::AllocateArray_850d((*this).zone_, length)
    }
}

impl ZoneAllocator_3144 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_8291 {
        Zone::AllocateArray_91c7((*this).zone_, length)
    }
}

impl ZoneAllocator_a285 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_b09d {
        Zone::AllocateArray_96c3((*this).zone_, length)
    }
}

impl ZoneAllocator_485c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_bb96 {
        Zone::AllocateArray_af94((*this).zone_, length)
    }
}

impl ZoneAllocator_bec2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_8293 {
        Zone::AllocateArray_3302((*this).zone_, length)
    }
}

impl ZoneAllocator_6299 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_1af7 {
        Zone::AllocateArray_8740((*this).zone_, length)
    }
}

impl ZoneAllocator_852a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_817c {
        Zone::AllocateArray_107c((*this).zone_, length)
    }
}

impl ZoneAllocator_0b7b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_4a0d {
        Zone::AllocateArray_6034((*this).zone_, length)
    }
}

impl ZoneAllocator_7adc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_daaa {
        Zone::AllocateArray_598d((*this).zone_, length)
    }
}

impl ZoneAllocator_bf20 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_a2d9 {
        Zone::AllocateArray_c93a((*this).zone_, length)
    }
}

impl ZoneAllocator_2b9a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_9127 {
        Zone::AllocateArray_0bd8((*this).zone_, length)
    }
}

impl ZoneAllocator_a2fb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_tuple_ValueNode_ptr_i32_void_ptr {
        Zone::AllocateArray_3ebd((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_u32_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_u32_void_ptr {
        Zone::AllocateArray_a461((*this).zone_, length)
    }
}

impl ZoneAllocator_c082 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_Handle_SourceTextModule_void_ptr {
        Zone::AllocateArray_6af7((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_Impl_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_Impl_ptr_void_ptr {
        Zone::AllocateArray_8efb((*this).zone_, length)
    }
}

impl ZoneAllocator_ddaf {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_InstructionOperand_void_ptr {
        Zone::AllocateArray_b7c0((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_Candidate_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_Candidate_void_ptr {
        Zone::internal_AllocateArray_043e_usize_115_9043e((*this).zone_, length)
    }
}

impl ZoneAllocator_eed1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_LiveRange_ptr_void_ptr {
        Zone::AllocateArray_adb7((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_Node_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_Node_ptr_void_ptr {
        Zone::AllocateArray_cddd((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_RpoNumber_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_RpoNumber_void_ptr {
        Zone::AllocateArray_329f((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_OpIndex_void_ptr {
        Zone::AllocateArray_710c((*this).zone_, length)
    }
}

impl ZoneAllocator_4781 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_StoreLoadInfo_StoreOp_void_ptr {
        Zone::AllocateArray_8f4e((*this).zone_, length)
    }
}

impl ZoneAllocator_4ad9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_InlinedAllocation_ptr_void_ptr {
        Zone::AllocateArray_ae5e((*this).zone_, length)
    }
}

impl ZoneAllocator___tree_node_PropertyKey_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_PropertyKey_void_ptr {
        Zone::AllocateArray_84f4((*this).zone_, length)
    }
}

impl ZoneAllocator_b107 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_ValueNode_ptr_void_ptr {
        Zone::AllocateArray_c7af((*this).zone_, length)
    }
}

impl ZoneAllocator_355f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
        Zone::AllocateArray_26fe((*this).zone_, length)
    }
}

impl ZoneAllocator_ed19 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut pair_const_PendingAssessment_ptr_i32 {
        Zone::AllocateArray_820b((*this).zone_, length)
    }
}

impl ZoneAllocator_pair_ValueNode_ptr_Field {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut pair_ValueNode_ptr_Field {
        Zone::AllocateArray_525a((*this).zone_, length)
    }
}

impl ZoneAllocator_tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut tuple_ValueNode_ptr_i32 {
        Zone::AllocateArray_ea31((*this).zone_, length)
    }
}

impl ZoneAllocator_usize_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut usize {
        Zone::AllocateArray_usize_ptr_usize_ptr_array((*this).zone_, length)
    }
}

impl ZoneAllocator_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut usize {
        Zone::AllocateArray_usize_usize_array((*this).zone_, length)
    }
}

impl ZoneAllocator_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut DeoptimizationLiteral {
        Zone::AllocateArray_0a12((*this).zone_, length)
    }
}

impl ZoneAllocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut DeoptimizationLiteral {
        Zone::AllocateArray_01ef((*this).zone_, length)
    }
}

impl ZoneAllocator_7468 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
        Zone::AllocateArray_0d19((*this).zone_, length)
    }
}

impl ZoneAllocator_824f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut Handle_InState_SourceTextModule_5_6 {
        Zone::AllocateArray_f9d1((*this).zone_, length)
    }
}

impl ZoneAllocator_Handle_TrustedObject_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut Handle_TrustedObject {
        Zone::AllocateArray_8971((*this).zone_, length)
    }
}

impl ZoneAllocator_Handle_TrustedObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut Handle_TrustedObject {
        Zone::AllocateArray_a765((*this).zone_, length)
    }
}

impl ZoneAllocator_ExportClauseData {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut Parser_ExportClauseData {
        Zone::AllocateArray_ExportClauseData_c58c((*this).zone_, length)
    }
}

impl ZoneAllocator_CompressedEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SafepointTableBuilder_CompressedEntry {
        Zone::AllocateArray_1c77((*this).zone_, length)
    }
}

impl ZoneAllocator_CompressedEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SafepointTableBuilder_CompressedEntry {
        Zone::AllocateArray_CompressedEntry_db15((*this).zone_, length)
    }
}

impl ZoneAllocator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut *mut BasicBlock {
        Zone::AllocateArray_0e81((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_BasicBlock_ptr_501fb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut BasicBlock {
        Zone::AllocateArray_BasicBlock_ptr_451e((*this).zone_, length)
    }
}

impl ZoneAllocator_LoopStackEntry_ptr {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        Zone::AllocateArray_693d((*this).zone_, length)
    }
}

impl ZoneAllocator_LoopStackEntry {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        Zone::AllocateArray_LoopStackEntry_0166((*this).zone_, length)
    }
}

impl ZoneAllocator_ExceptionHandler_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        Zone::AllocateArray_992d((*this).zone_, length)
    }
}

impl ZoneAllocator_ExceptionHandler {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut BytecodeGraphBuilder_ExceptionHandler {
        Zone::AllocateArray_ExceptionHandler_d914((*this).zone_, length)
    }
}

impl ZoneAllocator_IteratorsStates_ptr {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        Zone::AllocateArray_1240((*this).zone_, length)
    }
}

impl ZoneAllocator_IteratorsStates {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        Zone::AllocateArray_IteratorsStates_9c9b((*this).zone_, length)
    }
}

impl ZoneAllocator_DFSStackEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut ControlEquivalence_DFSStackEntry {
        Zone::AllocateArray_9765((*this).zone_, length)
    }
}

impl ZoneAllocator_DFSStackEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut ControlEquivalence_DFSStackEntry {
        Zone::AllocateArray_DFSStackEntry_805a((*this).zone_, length)
    }
}

impl ZoneAllocator_DeoptimizationExit_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut *mut DeoptimizationExit {
        Zone::AllocateArray_6dbe((*this).zone_, length)
    }
}

impl ZoneAllocator_DeoptimizationExit_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut DeoptimizationExit {
        Zone::AllocateArray_59a7((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_NodeState_ptr_a1832 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut EffectGraphReducer_NodeState {
        Zone::AllocateArray_NodeState_ptr_f915((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_NodeState_51e5d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut EffectGraphReducer_NodeState {
        Zone::internal_AllocateArray_NodeState_NodeState_array_usize_115_446b2((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_NodeState_ptr_eda96 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut GraphReducer_NodeState {
        Zone::AllocateArray_NodeState_ptr_13bb((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_NodeState_eceb2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut GraphReducer_NodeState {
        Zone::internal_AllocateArray_NodeState_NodeState_array_usize_115_4578d((*this).zone_, length)
    }
}

impl ZoneAllocator_Instruction_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut Instruction {
        Zone::AllocateArray_Instruction_ptr_69fd((*this).zone_, length)
    }
}

impl ZoneAllocator_ScheduleGraphNode_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        Zone::AllocateArray_06e6((*this).zone_, length)
    }
}

impl ZoneAllocator_MapRef {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut MapRef {
        Zone::AllocateArray_MapRef_MapRef_array((*this).zone_, length)
    }
}

impl ZoneAllocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut *mut Node {
        Zone::AllocateArray_Node_ptr_ptr_Node_ptr_ptr_array((*this).zone_, length)
    }
}

impl ZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut Node {
        Zone::internal_AllocateArray_Node_ptr_Node_ptr_array_usize_115_42a0f((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_NodeState_ptr_1f5d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut RepresentationSelector_NodeState {
        Zone::AllocateArray_NodeState_ptr_c72c((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_NodeState_8067a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut RepresentationSelector_NodeState {
        Zone::internal_AllocateArray_NodeState_NodeState_array_usize_115_492e6((*this).zone_, length)
    }
}

impl ZoneAllocator_RpoNumber_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut RpoNumber {
        Zone::AllocateArray_RpoNumber_ptr_1ed7((*this).zone_, length)
    }
}

impl ZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut RpoNumber {
        Zone::AllocateArray_RpoNumber_RpoNumber_array((*this).zone_, length)
    }
}

impl ZoneAllocator_Block_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut Block {
        Zone::AllocateArray_Block_ptr_Block_ptr_array((*this).zone_, length)
    }
}

impl ZoneAllocator_OpIndex_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut OpIndex {
        Zone::AllocateArray_OpIndex_ptr_OpIndex_ptr_array((*this).zone_, length)
    }
}

impl ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut OpIndex {
        Zone::AllocateArray_OpIndex_OpIndex_array((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_f74eb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_bool_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_053d((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_83ced {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_bool_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_2c14c((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_ed886 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_b99a((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_f8425 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_6a154((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_d14e3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_b953((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_3ff5d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_40207((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_83857 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        Zone::AllocateArray_SnapshotData_ptr_a0f1((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_e5487 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_cc555((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_58abb {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_4d7b((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_7d3bd {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_821ae((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_f5f0a {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        Zone::AllocateArray_SnapshotData_ptr_81e2((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_baff9 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_55edc((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_e48c2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_2e4d((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_46821 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_8e6a_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_a7c1d((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_66755 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_Type_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_e636((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_47d44 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_Type_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_47299((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_38fea {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_d27c((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_1456b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_9cf14((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_1e1ee {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut FieldValuesTable_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_56bf((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_3346e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut FieldValuesTable_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_0cc08((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_ptr_9e8ac {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        Zone::AllocateArray_SnapshotData_ptr_3bc2((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_SnapshotData_7338b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTable_ValueType_SnapshotData {
        Zone::internal_AllocateArray_SnapshotData_SnapshotData_array_usize_115_df59e((*this).zone_, length)
    }
}

impl ZoneAllocator_2552 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
        Zone::AllocateArray_c922((*this).zone_, length)
    }
}

impl ZoneAllocator_bb1f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_bool_NoKeyData {
        Zone::AllocateArray_c63d((*this).zone_, length)
    }
}

impl ZoneAllocator_24ec {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        Zone::AllocateArray_dc91((*this).zone_, length)
    }
}

impl ZoneAllocator_2eb6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        Zone::AllocateArray_427a((*this).zone_, length)
    }
}

impl ZoneAllocator_d415 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        Zone::AllocateArray_852f((*this).zone_, length)
    }
}

impl ZoneAllocator_190c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        Zone::AllocateArray_7524((*this).zone_, length)
    }
}

impl ZoneAllocator_6d49 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        Zone::AllocateArray_bbdc((*this).zone_, length)
    }
}

impl ZoneAllocator_0392 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        Zone::AllocateArray_f30d((*this).zone_, length)
    }
}

impl ZoneAllocator_47ce {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        Zone::AllocateArray_f1db((*this).zone_, length)
    }
}

impl ZoneAllocator_8d8e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_OpIndex_VariableData {
        Zone::AllocateArray_f1bc((*this).zone_, length)
    }
}

impl ZoneAllocator_8c0e {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        Zone::AllocateArray_ac1c((*this).zone_, length)
    }
}

impl ZoneAllocator_0fba {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        Zone::AllocateArray_0f36((*this).zone_, length)
    }
}

impl ZoneAllocator_cf31 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_9c35 {
        Zone::AllocateArray_c2e3((*this).zone_, length)
    }
}

impl ZoneAllocator_5ca6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_9c35 {
        Zone::AllocateArray_7231((*this).zone_, length)
    }
}

impl ZoneAllocator_0606 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
        Zone::AllocateArray_5d04((*this).zone_, length)
    }
}

impl ZoneAllocator_f384 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_Type_NoKeyData {
        Zone::AllocateArray_5c38((*this).zone_, length)
    }
}

impl ZoneAllocator_8a5e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        Zone::AllocateArray_a0ea((*this).zone_, length)
    }
}

impl ZoneAllocator_5a78 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        Zone::AllocateArray_42ad((*this).zone_, length)
    }
}

impl ZoneAllocator_8b9d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        Zone::AllocateArray_7f20((*this).zone_, length)
    }
}

impl ZoneAllocator_dcd0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        Zone::AllocateArray_6a84((*this).zone_, length)
    }
}

impl ZoneAllocator_086d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        Zone::AllocateArray_332a((*this).zone_, length)
    }
}

impl ZoneAllocator_e674 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry_ValueType_NoKeyData {
        Zone::AllocateArray_2336((*this).zone_, length)
    }
}

impl ZoneAllocator_ShuffleWindow {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
        Zone::AllocateArray_ShuffleWindow_1705((*this).zone_, length)
    }
}

impl ZoneAllocator_RegisterInfo_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        Zone::AllocateArray_4a2c((*this).zone_, length)
    }
}

impl ZoneAllocator_RegisterInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        Zone::AllocateArray_RegisterInfo_ptr_f723((*this).zone_, length)
    }
}

impl internal_ZoneAllocator_BasicBlock_ptr_34ff7 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock {
        Zone::AllocateArray_BasicBlock_ptr_89d3((*this).zone_, length)
    }
}

impl ZoneAllocator_InlinedAllocation_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut InlinedAllocation {
        Zone::AllocateArray_a2b2((*this).zone_, length)
    }
}

impl ZoneAllocator_LoopEffects_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut *mut LoopEffects {
        Zone::AllocateArray_4594((*this).zone_, length)
    }
}

impl ZoneAllocator_LoopEffects_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut LoopEffects {
        Zone::AllocateArray_LoopEffects_ptr_4052((*this).zone_, length)
    }
}

impl ZoneAllocator_HandlerTableEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        Zone::AllocateArray_6de5((*this).zone_, length)
    }
}

impl ZoneAllocator_HandlerTableEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut MaglevGraphBuilder_HandlerTableEntry {
        Zone::AllocateArray_5354((*this).zone_, length)
    }
}

impl ZoneAllocator_Interval {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut Interval {
        Zone::AllocateArray_Interval_Interval_array((*this).zone_, length)
    }
}

impl ZoneAllocator_Tree_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut Tree {
        Zone::AllocateArray_Tree_ptr_Tree_ptr_array((*this).zone_, length)
    }
}

impl ZoneAllocator_Value {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut Value {
        Zone::internal_AllocateArray_Value_Value_array_usize_115_4fd29((*this).zone_, length)
    }
}

impl ZoneAllocator_LiftoffVarState {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut LiftoffVarState {
        Zone::AllocateArray_LiftoffVarState_d46e((*this).zone_, length)
    }
}

impl ZoneAllocator_i8 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.zone_ == other.zone_ }
}

impl ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.zone_ == other.zone_ }
}

impl ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.zone_ == other.zone_ }
}

impl ZoneAllocator_i8 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_const_AstModuleRequest_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_const_CompilationDependency_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_const_Block_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_const_Operation_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneIntAllocator {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_7a37 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator___hash_node_OpIndex_void_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_f64_u32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_OsrScopeState {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_i32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_7e77 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_42b5 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6874 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_BasicBlock_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_Environment_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_Constant {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_04bd {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_b000 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_Node_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_d02e {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_PhiMapValue_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6171 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_Variable {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_ContextScopeInfo {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_Int32Constant_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_i32_SmiConstant_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_a1d1 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_isize_Node_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_808d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_pair_i32_i8_Node_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_4e02 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5776 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_f01c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_cd4e {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6557 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_e599 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5891 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_u32_bool {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_u32_i32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_u32_u32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_a91e {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_d443 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_a316 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_8b99 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_47cc {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_u32_State {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_u32_VirtualObject_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_70a8 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_u32_MovableLabel {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_94c0 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5099 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_9c54 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_9f78 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5c3c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_AstRawString_ptr_i32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_dcaa {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_523c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_da50 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_3298 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_8e0b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_747b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Tagged_Smi_u32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_MoveKey_Dummy {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_MoveKey_usize {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_85a7 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_415e {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_4765 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_3628 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_c355 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_62fd {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_f9ef {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_92e6_e92e6 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_ed19 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5c1b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_292a {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_3cb0 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_8e37 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Variable_Node_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6e76 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_AllocateOp_ptr_u32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_7d2d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Block_ptr_LoopInfo {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_2b35 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_819b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_93c7 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_OpIndex_usize {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_9377 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6a00 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_0afe {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_OpIndex_BlockIndex {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_OpIndex_PackNode_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5e4d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_9cbb {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6244 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_3338 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_OpIndex_ValueType {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_8101 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_e75c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_2d93 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_4cc7 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_7777 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_NodeBase_ptr_OpIndex {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_ObjectField_Key {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_70c4 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6b34 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_fa75 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Node_ptr_bool {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Node_ptr_i32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_d349 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_e4eb {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_8e04 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_eaf6 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6d3c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_ff56 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_e7ae {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_b844 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Block_ptr_BlockPhis {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_7189 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_941c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5449 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_de54 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_399b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_3b55 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_eebc {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_1b93 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_2516 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_NodeBase_ptr_Snapshot {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_f68d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_Phi_ptr_Phi_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_ValueNode_ptr_isize {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_40c4 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_039b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_pair_const_ValueNode_ptr_Range {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_3672 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_6a40 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_usize {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_edff {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_824f {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_cb63 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Handle_Module {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Handle_SourceTextModule {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Handle_String_ {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Handle_TrustedObject {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_CompressedEntry {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Tagged_SourceTextModule {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_BasicBlock_ptr_501fb {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_LoopStackEntry {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_ExceptionHandler {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_IteratorsStates {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Impl_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Bracket {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_DFSStackEntry {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_DeoptimizationExit_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_NodeState_51e5d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_NodeState_eceb2 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_InstructionOperand {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Candidate {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_LiveRange_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_NodeState_8067a {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_83ced {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_f8425 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_3ff5d {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_e5487 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_7d3bd {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_baff9 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_46821 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_47d44 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_1456b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_3346e {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_SnapshotData_7338b {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_bb1f {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_2eb6 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_190c {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_0392 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_8d8e {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_0fba {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5ca6 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_f384 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_5a78 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_dcd0 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_e674 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_StoreLoadInfo_StoreOp {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_V_None_ {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_BytecodeLabel {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_RegisterInfo_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl internal_ZoneAllocator_BasicBlock_ptr_34ff7 {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_InlinedAllocation_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_LoopEffects_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_HandlerTableEntry {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Phi_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_PropertyKey {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_ValueNode_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_BFEntry {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_Lookaround_ptr {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

impl ZoneAllocator_LiftoffVarState {
    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

// A recycling zone allocator maintains a free list of deallocated chunks
// to reuse on subsequent allocations. The free list management is purposely
// very simple and works best for data-structures which regularly allocate and
// free blocks of similar sized memory (such as std::deque).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_i32_ptr {
    pub base: ZoneAllocator_i32_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_i32_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_i32 {
    pub base: ZoneIntAllocator,
    pub free_list_: *mut RecyclingZoneAllocator_i32_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_9cb8 {
    pub base: ZoneAllocator_355f,
    pub free_list_: *mut RecyclingZoneAllocator_9cb8_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_120f {
    pub base: ZoneAllocator_ed19,
    pub free_list_: *mut RecyclingZoneAllocator_120f_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_usize_ptr {
    pub base: ZoneAllocator_usize_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_usize_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_usize {
    pub base: ZoneAllocator_usize,
    pub free_list_: *mut RecyclingZoneAllocator_usize_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationLiteral_ptr {
    pub base: ZoneAllocator_DeoptimizationLiteral_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_DeoptimizationLiteral_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationLiteral {
    pub base: ZoneAllocator_DeoptimizationLiteral,
    pub free_list_: *mut RecyclingZoneAllocator_DeoptimizationLiteral_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_fb77 {
    pub base: ZoneAllocator_7468,
    pub free_list_: *mut RecyclingZoneAllocator_fb77_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_0574 {
    pub base: ZoneAllocator_824f,
    pub free_list_: *mut RecyclingZoneAllocator_0574_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Handle_TrustedObject_ptr {
    pub base: ZoneAllocator_Handle_TrustedObject_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_Handle_TrustedObject_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Handle_TrustedObject {
    pub base: ZoneAllocator_Handle_TrustedObject,
    pub free_list_: *mut RecyclingZoneAllocator_Handle_TrustedObject_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_CompressedEntry_ptr {
    pub base: ZoneAllocator_CompressedEntry_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_CompressedEntry_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_CompressedEntry {
    pub base: ZoneAllocator_CompressedEntry,
    pub free_list_: *mut RecyclingZoneAllocator_CompressedEntry_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_BasicBlock_ptr_ptr {
    pub base: ZoneAllocator_BasicBlock_ptr_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_BasicBlock_ptr_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_BasicBlock_ptr {
    pub base: internal_ZoneAllocator_BasicBlock_ptr_501fb,
    pub free_list_: *mut RecyclingZoneAllocator_BasicBlock_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopStackEntry_ptr {
    pub base: ZoneAllocator_LoopStackEntry_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_LoopStackEntry_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopStackEntry {
    pub base: ZoneAllocator_LoopStackEntry,
    pub free_list_: *mut RecyclingZoneAllocator_LoopStackEntry_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ExceptionHandler_ptr {
    pub base: ZoneAllocator_ExceptionHandler_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_ExceptionHandler_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ExceptionHandler {
    pub base: ZoneAllocator_ExceptionHandler,
    pub free_list_: *mut RecyclingZoneAllocator_ExceptionHandler_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_IteratorsStates_ptr {
    pub base: ZoneAllocator_IteratorsStates_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_IteratorsStates_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_IteratorsStates {
    pub base: ZoneAllocator_IteratorsStates,
    pub free_list_: *mut RecyclingZoneAllocator_IteratorsStates_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DFSStackEntry_ptr {
    pub base: ZoneAllocator_DFSStackEntry_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_DFSStackEntry_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DFSStackEntry {
    pub base: ZoneAllocator_DFSStackEntry,
    pub free_list_: *mut RecyclingZoneAllocator_DFSStackEntry_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr {
    pub base: ZoneAllocator_DeoptimizationExit_ptr_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationExit_ptr {
    pub base: ZoneAllocator_DeoptimizationExit_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_ptr_91ae7 {
    pub base: internal_ZoneAllocator_NodeState_ptr_a1832,
    pub free_list_: *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_bfd40,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_4261c {
    pub base: internal_ZoneAllocator_NodeState_51e5d,
    pub free_list_: *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_fdf2b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac {
    pub base: internal_ZoneAllocator_NodeState_ptr_eda96,
    pub free_list_: *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_34a9c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_bd13e {
    pub base: internal_ZoneAllocator_NodeState_eceb2,
    pub free_list_: *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_dd9d8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Node_ptr_ptr {
    pub base: ZoneAllocator_Node_ptr_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_Node_ptr_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Node_ptr {
    pub base: ZoneAllocator_Node_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_Node_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_ptr_55bd5 {
    pub base: internal_ZoneAllocator_NodeState_ptr_1f5d4,
    pub free_list_: *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_ee93c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_9628a {
    pub base: internal_ZoneAllocator_NodeState_8067a,
    pub free_list_: *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_dfc78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RpoNumber_ptr {
    pub base: ZoneAllocator_RpoNumber_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_RpoNumber_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RpoNumber {
    pub base: ZoneAllocator_RpoNumber,
    pub free_list_: *mut RecyclingZoneAllocator_RpoNumber_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_OpIndex_ptr {
    pub base: ZoneAllocator_OpIndex_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_OpIndex_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_OpIndex {
    pub base: ZoneAllocator_OpIndex,
    pub free_list_: *mut RecyclingZoneAllocator_OpIndex_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_f74eb,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_d42ce {
    pub base: internal_ZoneAllocator_SnapshotData_83ced,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_94731 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_ed886,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_4ef00 {
    pub base: internal_ZoneAllocator_SnapshotData_f8425,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_d14e3,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_dcdaa {
    pub base: internal_ZoneAllocator_SnapshotData_3ff5d,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_24568 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_83857,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_faffd {
    pub base: internal_ZoneAllocator_SnapshotData_e5487,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_58abb,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_8f521 {
    pub base: internal_ZoneAllocator_SnapshotData_7d3bd,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_f5f0a,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_b67b5 {
    pub base: internal_ZoneAllocator_SnapshotData_baff9,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_e48c2,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_de640 {
    pub base: internal_ZoneAllocator_SnapshotData_46821,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_66755,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_2b7b6 {
    pub base: internal_ZoneAllocator_SnapshotData_47d44,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_83678 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_38fea,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_2f703 {
    pub base: internal_ZoneAllocator_SnapshotData_1456b,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_1e1ee,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_79755 {
    pub base: internal_ZoneAllocator_SnapshotData_3346e,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7 {
    pub base: internal_ZoneAllocator_SnapshotData_ptr_9e8ac,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_c9ef4 {
    pub base: internal_ZoneAllocator_SnapshotData_7338b,
    pub free_list_: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_27d4 {
    pub base: ZoneAllocator_2552,
    pub free_list_: *mut RecyclingZoneAllocator_27d4_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_9251 {
    pub base: ZoneAllocator_bb1f,
    pub free_list_: *mut RecyclingZoneAllocator_9251_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_b397 {
    pub base: ZoneAllocator_24ec,
    pub free_list_: *mut RecyclingZoneAllocator_b397_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_b8d8 {
    pub base: ZoneAllocator_2eb6,
    pub free_list_: *mut RecyclingZoneAllocator_b8d8_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_50d9 {
    pub base: ZoneAllocator_d415,
    pub free_list_: *mut RecyclingZoneAllocator_50d9_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_53d5 {
    pub base: ZoneAllocator_190c,
    pub free_list_: *mut RecyclingZoneAllocator_53d5_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_7aae {
    pub base: ZoneAllocator_6d49,
    pub free_list_: *mut RecyclingZoneAllocator_7aae_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ba6a {
    pub base: ZoneAllocator_0392,
    pub free_list_: *mut RecyclingZoneAllocator_ba6a_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_e18e {
    pub base: ZoneAllocator_47ce,
    pub free_list_: *mut RecyclingZoneAllocator_e18e_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_f1a1 {
    pub base: ZoneAllocator_8d8e,
    pub free_list_: *mut RecyclingZoneAllocator_f1a1_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_c265 {
    pub base: ZoneAllocator_8c0e,
    pub free_list_: *mut RecyclingZoneAllocator_c265_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_6d78 {
    pub base: ZoneAllocator_0fba,
    pub free_list_: *mut RecyclingZoneAllocator_6d78_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_5840 {
    pub base: ZoneAllocator_cf31,
    pub free_list_: *mut RecyclingZoneAllocator_5840_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_60cc {
    pub base: ZoneAllocator_5ca6,
    pub free_list_: *mut RecyclingZoneAllocator_60cc_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_2561 {
    pub base: ZoneAllocator_0606,
    pub free_list_: *mut RecyclingZoneAllocator_2561_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_da3e {
    pub base: ZoneAllocator_f384,
    pub free_list_: *mut RecyclingZoneAllocator_da3e_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_be82 {
    pub base: ZoneAllocator_8a5e,
    pub free_list_: *mut RecyclingZoneAllocator_be82_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_b59e {
    pub base: ZoneAllocator_5a78,
    pub free_list_: *mut RecyclingZoneAllocator_b59e_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_016b {
    pub base: ZoneAllocator_8b9d,
    pub free_list_: *mut RecyclingZoneAllocator_016b_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_f760 {
    pub base: ZoneAllocator_dcd0,
    pub free_list_: *mut RecyclingZoneAllocator_f760_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_64b1 {
    pub base: ZoneAllocator_086d,
    pub free_list_: *mut RecyclingZoneAllocator_64b1_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_61d1 {
    pub base: ZoneAllocator_e674,
    pub free_list_: *mut RecyclingZoneAllocator_61d1_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RegisterInfo_ptr_ptr {
    pub base: ZoneAllocator_RegisterInfo_ptr_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_RegisterInfo_ptr_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RegisterInfo_ptr {
    pub base: ZoneAllocator_RegisterInfo_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_RegisterInfo_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopEffects_ptr_ptr {
    pub base: ZoneAllocator_LoopEffects_ptr_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_LoopEffects_ptr_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopEffects_ptr {
    pub base: ZoneAllocator_LoopEffects_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_LoopEffects_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_HandlerTableEntry_ptr {
    pub base: ZoneAllocator_HandlerTableEntry_ptr,
    pub free_list_: *mut RecyclingZoneAllocator_HandlerTableEntry_ptr_FreeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_HandlerTableEntry {
    pub base: ZoneAllocator_HandlerTableEntry,
    pub free_list_: *mut RecyclingZoneAllocator_HandlerTableEntry_FreeBlock,
}

impl RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneIntAllocator::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_i32_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_120f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_ed19::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_120f_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_usize {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_usize::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_usize_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_DeoptimizationLiteral::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_DeoptimizationLiteral_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_0574 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_824f::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_0574_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_Handle_TrustedObject {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_Handle_TrustedObject::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_Handle_TrustedObject_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_CompressedEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_CompressedEntry::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_CompressedEntry_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_BasicBlock_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_BasicBlock_ptr_501fb::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_BasicBlock_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_LoopStackEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_LoopStackEntry::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_LoopStackEntry_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_ExceptionHandler {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_ExceptionHandler::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_ExceptionHandler_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_IteratorsStates {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_IteratorsStates::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_IteratorsStates_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_DFSStackEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_DFSStackEntry::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_DFSStackEntry_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationExit_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_DeoptimizationExit_ptr::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_DeoptimizationExit_ptr_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_4261c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_NodeState_51e5d::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_NodeState_FreeBlock_fdf2b>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_bd13e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_NodeState_eceb2::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_NodeState_FreeBlock_dd9d8>(),
        }
    }
}

impl RecyclingZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_Node_ptr::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_Node_ptr_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_9628a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_NodeState_8067a::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_NodeState_FreeBlock_dfc78>(),
        }
    }
}

impl RecyclingZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_RpoNumber::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_RpoNumber_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_OpIndex::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_OpIndex_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_d42ce {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_83ced::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_4ef00 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_f8425::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_dcdaa {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_3ff5d::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_faffd {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_e5487::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_8f521 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_7d3bd::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_b67b5 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_baff9::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_de640 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_46821::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_2b7b6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_47d44::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_2f703 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_1456b::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_79755 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_3346e::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c9ef4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_7338b::new(zone),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be>(),
        }
    }
}

impl RecyclingZoneAllocator_9251 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_bb1f::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_9251_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_b8d8 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_2eb6::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_b8d8_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_53d5 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_190c::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_53d5_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_ba6a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_0392::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_ba6a_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_f1a1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_8d8e::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_f1a1_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_6d78 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_0fba::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_6d78_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_60cc {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_5ca6::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_60cc_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_da3e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_f384::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_da3e_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_b59e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_5a78::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_b59e_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_f760 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_dcd0::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_f760_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_61d1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_e674::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_61d1_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_RegisterInfo_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_RegisterInfo_ptr::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_RegisterInfo_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_LoopEffects_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_LoopEffects_ptr::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_LoopEffects_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_HandlerTableEntry {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator_HandlerTableEntry::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_HandlerTableEntry_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_i32_ptr {
    #[inline]
    pub unsafe fn new_i32(other: RecyclingZoneAllocator_i32) -> Self {
        Self {
            base: ZoneAllocator_i32_ptr::new_i32(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_i32_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_9cb8 {
    #[inline]
    pub unsafe fn new_4433(other: RecyclingZoneAllocator_120f) -> Self {
        Self {
            base: ZoneAllocator_355f::new_d950(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_9cb8_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_usize_ptr {
    #[inline]
    pub unsafe fn new_usize(other: RecyclingZoneAllocator_usize) -> Self {
        Self {
            base: ZoneAllocator_usize_ptr::new_usize(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_usize_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn new_DeoptimizationLiteral(other: RecyclingZoneAllocator_DeoptimizationLiteral) -> Self {
        Self {
            base: ZoneAllocator_DeoptimizationLiteral_ptr::new_DeoptimizationLiteral(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_DeoptimizationLiteral_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_fb77 {
    #[inline]
    pub unsafe fn new_b336(other: RecyclingZoneAllocator_0574) -> Self {
        Self {
            base: ZoneAllocator_7468::new_e5ec(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_fb77_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_Handle_TrustedObject_ptr {
    #[inline]
    pub unsafe fn new_Handle_TrustedObject(other: RecyclingZoneAllocator_Handle_TrustedObject) -> Self {
        Self {
            base: ZoneAllocator_Handle_TrustedObject_ptr::new_Handle_TrustedObject(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_Handle_TrustedObject_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_CompressedEntry_ptr {
    #[inline]
    pub unsafe fn new_CompressedEntry(other: RecyclingZoneAllocator_CompressedEntry) -> Self {
        Self {
            base: ZoneAllocator_CompressedEntry_ptr::new_CompressedEntry(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_CompressedEntry_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn new_BasicBlock_ptr(other: RecyclingZoneAllocator_BasicBlock_ptr) -> Self {
        Self {
            base: ZoneAllocator_BasicBlock_ptr_ptr::new_BasicBlock_ptr(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_BasicBlock_ptr_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_LoopStackEntry_ptr {
    #[inline]
    pub unsafe fn new_LoopStackEntry(other: RecyclingZoneAllocator_LoopStackEntry) -> Self {
        Self {
            base: ZoneAllocator_LoopStackEntry_ptr::new_LoopStackEntry(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_LoopStackEntry_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_ExceptionHandler_ptr {
    #[inline]
    pub unsafe fn new_ExceptionHandler(other: RecyclingZoneAllocator_ExceptionHandler) -> Self {
        Self {
            base: ZoneAllocator_ExceptionHandler_ptr::new_ExceptionHandler(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_ExceptionHandler_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_IteratorsStates_ptr {
    #[inline]
    pub unsafe fn new_IteratorsStates(other: RecyclingZoneAllocator_IteratorsStates) -> Self {
        Self {
            base: ZoneAllocator_IteratorsStates_ptr::new_IteratorsStates(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_IteratorsStates_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_DFSStackEntry_ptr {
    #[inline]
    pub unsafe fn new_DFSStackEntry(other: RecyclingZoneAllocator_DFSStackEntry) -> Self {
        Self {
            base: ZoneAllocator_DFSStackEntry_ptr::new_DFSStackEntry(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_DFSStackEntry_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr {
    #[inline]
    pub unsafe fn new_DeoptimizationExit_ptr(other: RecyclingZoneAllocator_DeoptimizationExit_ptr) -> Self {
        Self {
            base: ZoneAllocator_DeoptimizationExit_ptr_ptr::new_DeoptimizationExit_ptr(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_91ae7 {
    #[inline]
    pub unsafe fn new_NodeState(other: internal_RecyclingZoneAllocator_NodeState_4261c) -> Self {
        Self {
            base: internal_ZoneAllocator_NodeState_ptr_a1832::new_NodeState(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_bfd40>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac {
    #[inline]
    pub unsafe fn new_NodeState(other: internal_RecyclingZoneAllocator_NodeState_bd13e) -> Self {
        Self {
            base: internal_ZoneAllocator_NodeState_ptr_eda96::new_NodeState(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_34a9c>(),
        }
    }
}

impl RecyclingZoneAllocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr(other: RecyclingZoneAllocator_Node_ptr) -> Self {
        Self {
            base: ZoneAllocator_Node_ptr_ptr::new_Node_ptr(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_Node_ptr_ptr_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_55bd5 {
    #[inline]
    pub unsafe fn new_NodeState(other: internal_RecyclingZoneAllocator_NodeState_9628a) -> Self {
        Self {
            base: internal_ZoneAllocator_NodeState_ptr_1f5d4::new_NodeState(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_ee93c>(),
        }
    }
}

impl RecyclingZoneAllocator_RpoNumber_ptr {
    #[inline]
    pub unsafe fn new_RpoNumber(other: RecyclingZoneAllocator_RpoNumber) -> Self {
        Self {
            base: ZoneAllocator_RpoNumber_ptr::new_RpoNumber(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_RpoNumber_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_OpIndex(other: RecyclingZoneAllocator_OpIndex) -> Self {
        Self {
            base: ZoneAllocator_OpIndex_ptr::new_OpIndex(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_OpIndex_ptr_FreeBlock>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_d42ce) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_f74eb::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_94731 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_4ef00) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_ed886::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_dcdaa) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_d14e3::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_24568 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_faffd) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_83857::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_8f521) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_58abb::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_b67b5) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_f5f0a::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_de640) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_e48c2::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_2b7b6) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_66755::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_83678 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_2f703) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_38fea::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_79755) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_1e1ee::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559>(),
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7 {
    #[inline]
    pub unsafe fn new_SnapshotData(other: internal_RecyclingZoneAllocator_SnapshotData_c9ef4) -> Self {
        Self {
            base: internal_ZoneAllocator_SnapshotData_ptr_9e8ac::new_SnapshotData(other.base),
            free_list_: std::ptr::null_mut::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0>(),
        }
    }
}

impl RecyclingZoneAllocator_27d4 {
    #[inline]
    pub unsafe fn new_5b03(other: RecyclingZoneAllocator_9251) -> Self {
        Self {
            base: ZoneAllocator_2552::new_2050(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_27d4_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_b397 {
    #[inline]
    pub unsafe fn new_9b0e(other: RecyclingZoneAllocator_b8d8) -> Self {
        Self {
            base: ZoneAllocator_24ec::new_6daf(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_b397_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_50d9 {
    #[inline]
    pub unsafe fn new_e295(other: RecyclingZoneAllocator_53d5) -> Self {
        Self {
            base: ZoneAllocator_d415::new_736f(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_50d9_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_7aae {
    #[inline]
    pub unsafe fn new_82a5(other: RecyclingZoneAllocator_ba6a) -> Self {
        Self {
            base: ZoneAllocator_6d49::new_8c61(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_7aae_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_e18e {
    #[inline]
    pub unsafe fn new_a44a(other: RecyclingZoneAllocator_f1a1) -> Self {
        Self {
            base: ZoneAllocator_47ce::new_5b2c(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_e18e_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_c265 {
    #[inline]
    pub unsafe fn new_42a2(other: RecyclingZoneAllocator_6d78) -> Self {
        Self {
            base: ZoneAllocator_8c0e::new_2cec(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_c265_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_5840 {
    #[inline]
    pub unsafe fn new_a4e7(other: RecyclingZoneAllocator_60cc) -> Self {
        Self {
            base: ZoneAllocator_cf31::new_4ef0(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_5840_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_2561 {
    #[inline]
    pub unsafe fn new_47bd(other: RecyclingZoneAllocator_da3e) -> Self {
        Self {
            base: ZoneAllocator_0606::new_8365(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_2561_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_be82 {
    #[inline]
    pub unsafe fn new_60c0(other: RecyclingZoneAllocator_b59e) -> Self {
        Self {
            base: ZoneAllocator_8a5e::new_b865(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_be82_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_016b {
    #[inline]
    pub unsafe fn new_a814(other: RecyclingZoneAllocator_f760) -> Self {
        Self {
            base: ZoneAllocator_8b9d::new_7aa7(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_016b_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_64b1 {
    #[inline]
    pub unsafe fn new_b785(other: RecyclingZoneAllocator_61d1) -> Self {
        Self {
            base: ZoneAllocator_086d::new_1ef5(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_64b1_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_RegisterInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new_RegisterInfo_ptr(other: RecyclingZoneAllocator_RegisterInfo_ptr) -> Self {
        Self {
            base: ZoneAllocator_RegisterInfo_ptr_ptr::new_RegisterInfo_ptr(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_RegisterInfo_ptr_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_LoopEffects_ptr_ptr {
    #[inline]
    pub unsafe fn new_LoopEffects_ptr(other: RecyclingZoneAllocator_LoopEffects_ptr) -> Self {
        Self {
            base: ZoneAllocator_LoopEffects_ptr_ptr::new_LoopEffects_ptr(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_LoopEffects_ptr_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_HandlerTableEntry_ptr {
    #[inline]
    pub unsafe fn new_HandlerTableEntry(other: RecyclingZoneAllocator_HandlerTableEntry) -> Self {
        Self {
            base: ZoneAllocator_HandlerTableEntry_ptr::new_HandlerTableEntry(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_HandlerTableEntry_ptr_FreeBlock>(),
        }
    }
}

impl RecyclingZoneAllocator_i32_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut i32 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut i32;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_i32_ptr::allocate(this as *mut ZoneAllocator_i32_ptr, n)
    }
}

impl RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut i32 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut i32;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneIntAllocator::allocate(this as *mut ZoneIntAllocator, n)
    }
}

impl RecyclingZoneAllocator_9cb8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut pair_const_PendingAssessment_ptr_i32;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_355f::allocate(this as *mut ZoneAllocator_355f, n)
    }
}

impl RecyclingZoneAllocator_120f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut pair_const_PendingAssessment_ptr_i32 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut pair_const_PendingAssessment_ptr_i32;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_ed19::allocate(this as *mut ZoneAllocator_ed19, n)
    }
}

impl RecyclingZoneAllocator_usize_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut usize {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut usize;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_usize_ptr::allocate(this as *mut ZoneAllocator_usize_ptr, n)
    }
}

impl RecyclingZoneAllocator_usize {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut usize {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut usize;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_usize::allocate(this as *mut ZoneAllocator_usize, n)
    }
}

impl RecyclingZoneAllocator_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut DeoptimizationLiteral {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut DeoptimizationLiteral;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_DeoptimizationLiteral_ptr::allocate(this as *mut ZoneAllocator_DeoptimizationLiteral_ptr, n)
    }
}

impl RecyclingZoneAllocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut DeoptimizationLiteral {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut DeoptimizationLiteral;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_DeoptimizationLiteral::allocate(this as *mut ZoneAllocator_DeoptimizationLiteral, n)
    }
}

impl RecyclingZoneAllocator_fb77 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut Handle_InState_SourceTextModule_5_6;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_7468::allocate(this as *mut ZoneAllocator_7468, n)
    }
}

impl RecyclingZoneAllocator_0574 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut Handle_InState_SourceTextModule_5_6 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut Handle_InState_SourceTextModule_5_6;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_824f::allocate(this as *mut ZoneAllocator_824f, n)
    }
}

impl RecyclingZoneAllocator_Handle_TrustedObject_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut Handle_TrustedObject {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut Handle_TrustedObject;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_Handle_TrustedObject_ptr::allocate(this as *mut ZoneAllocator_Handle_TrustedObject_ptr, n)
    }
}

impl RecyclingZoneAllocator_Handle_TrustedObject {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut Handle_TrustedObject {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut Handle_TrustedObject;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_Handle_TrustedObject::allocate(this as *mut ZoneAllocator_Handle_TrustedObject, n)
    }
}

impl RecyclingZoneAllocator_CompressedEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SafepointTableBuilder_CompressedEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SafepointTableBuilder_CompressedEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_CompressedEntry_ptr::allocate(this as *mut ZoneAllocator_CompressedEntry_ptr, n)
    }
}

impl RecyclingZoneAllocator_CompressedEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SafepointTableBuilder_CompressedEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SafepointTableBuilder_CompressedEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_CompressedEntry::allocate(this as *mut ZoneAllocator_CompressedEntry, n)
    }
}

impl RecyclingZoneAllocator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut *mut BasicBlock {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut *mut BasicBlock;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_BasicBlock_ptr_ptr::allocate(this as *mut ZoneAllocator_BasicBlock_ptr_ptr, n)
    }
}

impl RecyclingZoneAllocator_BasicBlock_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut BasicBlock {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut BasicBlock;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_BasicBlock_ptr_501fb::allocate(
            this as *mut internal_ZoneAllocator_BasicBlock_ptr_501fb,
            n,
        )
    }
}

impl RecyclingZoneAllocator_LoopStackEntry_ptr {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_LoopStackEntry_ptr::allocate(this as *mut ZoneAllocator_LoopStackEntry_ptr, n)
    }
}

impl RecyclingZoneAllocator_LoopStackEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_LoopStackEntry::allocate(this as *mut ZoneAllocator_LoopStackEntry, n)
    }
}

impl RecyclingZoneAllocator_ExceptionHandler_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut BytecodeGraphBuilder_ExceptionHandler;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_ExceptionHandler_ptr::allocate(this as *mut ZoneAllocator_ExceptionHandler_ptr, n)
    }
}

impl RecyclingZoneAllocator_ExceptionHandler {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut BytecodeGraphBuilder_ExceptionHandler {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut BytecodeGraphBuilder_ExceptionHandler;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_ExceptionHandler::allocate(this as *mut ZoneAllocator_ExceptionHandler, n)
    }
}

impl RecyclingZoneAllocator_IteratorsStates_ptr {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_IteratorsStates_ptr::allocate(this as *mut ZoneAllocator_IteratorsStates_ptr, n)
    }
}

impl RecyclingZoneAllocator_IteratorsStates {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_IteratorsStates::allocate(this as *mut ZoneAllocator_IteratorsStates, n)
    }
}

impl RecyclingZoneAllocator_DFSStackEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut ControlEquivalence_DFSStackEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut ControlEquivalence_DFSStackEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_DFSStackEntry_ptr::allocate(this as *mut ZoneAllocator_DFSStackEntry_ptr, n)
    }
}

impl RecyclingZoneAllocator_DFSStackEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut ControlEquivalence_DFSStackEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut ControlEquivalence_DFSStackEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_DFSStackEntry::allocate(this as *mut ZoneAllocator_DFSStackEntry, n)
    }
}

impl RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut *mut DeoptimizationExit {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut *mut DeoptimizationExit;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_DeoptimizationExit_ptr_ptr::allocate(this as *mut ZoneAllocator_DeoptimizationExit_ptr_ptr, n)
    }
}

impl RecyclingZoneAllocator_DeoptimizationExit_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut DeoptimizationExit {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut DeoptimizationExit;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_DeoptimizationExit_ptr::allocate(this as *mut ZoneAllocator_DeoptimizationExit_ptr, n)
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_91ae7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut EffectGraphReducer_NodeState {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut EffectGraphReducer_NodeState;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_NodeState_ptr_a1832::allocate(this as *mut internal_ZoneAllocator_NodeState_ptr_a1832, n)
    }
}

impl internal_RecyclingZoneAllocator_NodeState_4261c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut EffectGraphReducer_NodeState {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut EffectGraphReducer_NodeState;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_NodeState_51e5d::allocate(this as *mut internal_ZoneAllocator_NodeState_51e5d, n)
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut GraphReducer_NodeState {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut GraphReducer_NodeState;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_NodeState_ptr_eda96::allocate(this as *mut internal_ZoneAllocator_NodeState_ptr_eda96, n)
    }
}

impl internal_RecyclingZoneAllocator_NodeState_bd13e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut GraphReducer_NodeState {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut GraphReducer_NodeState;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_NodeState_eceb2::allocate(this as *mut internal_ZoneAllocator_NodeState_eceb2, n)
    }
}

impl RecyclingZoneAllocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut *mut Node {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut *mut Node;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_Node_ptr_ptr::allocate(this as *mut ZoneAllocator_Node_ptr_ptr, n)
    }
}

impl RecyclingZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut Node {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut Node;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_Node_ptr::allocate(this as *mut ZoneAllocator_Node_ptr, n)
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_55bd5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut RepresentationSelector_NodeState {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut RepresentationSelector_NodeState;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_NodeState_ptr_1f5d4::allocate(this as *mut internal_ZoneAllocator_NodeState_ptr_1f5d4, n)
    }
}

impl internal_RecyclingZoneAllocator_NodeState_9628a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut RepresentationSelector_NodeState {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut RepresentationSelector_NodeState;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_NodeState_8067a::allocate(this as *mut internal_ZoneAllocator_NodeState_8067a, n)
    }
}

impl RecyclingZoneAllocator_RpoNumber_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut RpoNumber {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut RpoNumber;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_RpoNumber_ptr::allocate(this as *mut ZoneAllocator_RpoNumber_ptr, n)
    }
}

impl RecyclingZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut RpoNumber {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut RpoNumber;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_RpoNumber::allocate(this as *mut ZoneAllocator_RpoNumber, n)
    }
}

impl RecyclingZoneAllocator_OpIndex_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut OpIndex {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut OpIndex;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_OpIndex_ptr::allocate(this as *mut ZoneAllocator_OpIndex_ptr, n)
    }
}

impl RecyclingZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut OpIndex {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut OpIndex;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_OpIndex::allocate(this as *mut ZoneAllocator_OpIndex, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_bool_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_bool_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_f74eb::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_f74eb,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_d42ce {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_bool_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_bool_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_83ced::allocate(this as *mut internal_ZoneAllocator_SnapshotData_83ced, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_94731 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_ed886::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_ed886,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_4ef00 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_const_ValueNode_ptr_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_f8425::allocate(this as *mut internal_ZoneAllocator_SnapshotData_f8425, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_d14e3::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_d14e3,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_dcdaa {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_MapMaskAndOr_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_MapMaskAndOr_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_3ff5d::allocate(this as *mut internal_ZoneAllocator_SnapshotData_3ff5d, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_24568 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val =
                (*this).free_list_ as *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_83857::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_83857,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_faffd {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_e5487::allocate(this as *mut internal_ZoneAllocator_SnapshotData_e5487, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_58abb::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_58abb,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_8f521 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_OpIndex_VariableData_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_7d3bd::allocate(this as *mut internal_ZoneAllocator_SnapshotData_7d3bd, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val =
                (*this).free_list_ as *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_f5f0a::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_f5f0a,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_b67b5 {
    #[inline]
    pub unsafe fn allocate(
        this: *mut Self,
        n: usize,
    ) -> *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_baff9::allocate(this as *mut internal_ZoneAllocator_SnapshotData_baff9, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_8e6a_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_e48c2::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_e48c2,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_de640 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_8e6a_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_8e6a_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_46821::allocate(this as *mut internal_ZoneAllocator_SnapshotData_46821, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_Type_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_Type_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_66755::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_66755,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_2b7b6 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_Type_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_Type_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_47d44::allocate(this as *mut internal_ZoneAllocator_SnapshotData_47d44, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_83678 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_38fea::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_38fea,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_2f703 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_ValueNode_ptr_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_ValueNode_ptr_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_1456b::allocate(this as *mut internal_ZoneAllocator_SnapshotData_1456b, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut FieldValuesTable_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut FieldValuesTable_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_1e1ee::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_1e1ee,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_79755 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut FieldValuesTable_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut FieldValuesTable_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_3346e::allocate(this as *mut internal_ZoneAllocator_SnapshotData_3346e, n)
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTable_ValueType_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_ptr_9e8ac::allocate(
            this as *mut internal_ZoneAllocator_SnapshotData_ptr_9e8ac,
            n,
        )
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c9ef4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTable_ValueType_SnapshotData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTable_ValueType_SnapshotData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        internal_ZoneAllocator_SnapshotData_7338b::allocate(this as *mut internal_ZoneAllocator_SnapshotData_7338b, n)
    }
}

impl RecyclingZoneAllocator_27d4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_bool_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_2552::allocate(this as *mut ZoneAllocator_2552, n)
    }
}

impl RecyclingZoneAllocator_9251 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_bool_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_bool_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_bb1f::allocate(this as *mut ZoneAllocator_bb1f, n)
    }
}

impl RecyclingZoneAllocator_b397 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_24ec::allocate(this as *mut ZoneAllocator_24ec, n)
    }
}

impl RecyclingZoneAllocator_b8d8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_2eb6::allocate(this as *mut ZoneAllocator_2eb6, n)
    }
}

impl RecyclingZoneAllocator_50d9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_d415::allocate(this as *mut ZoneAllocator_d415, n)
    }
}

impl RecyclingZoneAllocator_53d5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_190c::allocate(this as *mut ZoneAllocator_190c, n)
    }
}

impl RecyclingZoneAllocator_7aae {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_6d49::allocate(this as *mut ZoneAllocator_6d49, n)
    }
}

impl RecyclingZoneAllocator_ba6a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_0392::allocate(this as *mut ZoneAllocator_0392, n)
    }
}

impl RecyclingZoneAllocator_e18e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_OpIndex_VariableData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_47ce::allocate(this as *mut ZoneAllocator_47ce, n)
    }
}

impl RecyclingZoneAllocator_f1a1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_OpIndex_VariableData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_OpIndex_VariableData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_8d8e::allocate(this as *mut ZoneAllocator_8d8e, n)
    }
}

impl RecyclingZoneAllocator_c265 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_8c0e::allocate(this as *mut ZoneAllocator_8c0e, n)
    }
}

impl RecyclingZoneAllocator_6d78 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_0fba::allocate(this as *mut ZoneAllocator_0fba, n)
    }
}

impl RecyclingZoneAllocator_5840 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_9c35 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_9c35;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_cf31::allocate(this as *mut ZoneAllocator_cf31, n)
    }
}

impl RecyclingZoneAllocator_60cc {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_9c35 {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_9c35;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_5ca6::allocate(this as *mut ZoneAllocator_5ca6, n)
    }
}

impl RecyclingZoneAllocator_2561 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_Type_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_0606::allocate(this as *mut ZoneAllocator_0606, n)
    }
}

impl RecyclingZoneAllocator_da3e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_Type_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_Type_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_f384::allocate(this as *mut ZoneAllocator_f384, n)
    }
}

impl RecyclingZoneAllocator_be82 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_8a5e::allocate(this as *mut ZoneAllocator_8a5e, n)
    }
}

impl RecyclingZoneAllocator_b59e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_5a78::allocate(this as *mut ZoneAllocator_5a78, n)
    }
}

impl RecyclingZoneAllocator_016b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_8b9d::allocate(this as *mut ZoneAllocator_8b9d, n)
    }
}

impl RecyclingZoneAllocator_f760 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_ValueNode_ptr_ObjectField;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_dcd0::allocate(this as *mut ZoneAllocator_dcd0, n)
    }
}

impl RecyclingZoneAllocator_64b1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut SnapshotTableEntry_ValueType_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_086d::allocate(this as *mut ZoneAllocator_086d, n)
    }
}

impl RecyclingZoneAllocator_61d1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry_ValueType_NoKeyData {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut SnapshotTableEntry_ValueType_NoKeyData;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_e674::allocate(this as *mut ZoneAllocator_e674, n)
    }
}

impl RecyclingZoneAllocator_RegisterInfo_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_RegisterInfo_ptr_ptr::allocate(this as *mut ZoneAllocator_RegisterInfo_ptr_ptr, n)
    }
}

impl RecyclingZoneAllocator_RegisterInfo_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut BytecodeRegisterOptimizer_RegisterInfo;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_RegisterInfo_ptr::allocate(this as *mut ZoneAllocator_RegisterInfo_ptr, n)
    }
}

impl RecyclingZoneAllocator_LoopEffects_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut *mut LoopEffects {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut *mut LoopEffects;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_LoopEffects_ptr_ptr::allocate(this as *mut ZoneAllocator_LoopEffects_ptr_ptr, n)
    }
}

impl RecyclingZoneAllocator_LoopEffects_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut LoopEffects {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut LoopEffects;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_LoopEffects_ptr::allocate(this as *mut ZoneAllocator_LoopEffects_ptr, n)
    }
}

impl RecyclingZoneAllocator_HandlerTableEntry_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut *mut MaglevGraphBuilder_HandlerTableEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_HandlerTableEntry_ptr::allocate(this as *mut ZoneAllocator_HandlerTableEntry_ptr, n)
    }
}

impl RecyclingZoneAllocator_HandlerTableEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut MaglevGraphBuilder_HandlerTableEntry {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut MaglevGraphBuilder_HandlerTableEntry;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator_HandlerTableEntry::allocate(this as *mut ZoneAllocator_HandlerTableEntry, n)
    }
}

impl RecyclingZoneAllocator_i32_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut i32, n: usize) {
        if size_of::<*mut i32>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_i32_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_i32_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut i32, n: usize) {
        if size_of::<i32>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_i32_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_i32_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_9cb8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut pair_const_PendingAssessment_ptr_i32, n: usize) {
        if size_of::<*mut pair_const_PendingAssessment_ptr_i32>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_9cb8_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_9cb8_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_120f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut pair_const_PendingAssessment_ptr_i32, n: usize) {
        if size_of::<pair_const_PendingAssessment_ptr_i32>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_120f_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_120f_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_usize_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut usize, n: usize) {
        if size_of::<*mut usize>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_usize_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_usize_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_usize {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut usize, n: usize) {
        if size_of::<usize>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_usize_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_usize_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationLiteral_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut DeoptimizationLiteral, n: usize) {
        if size_of::<*mut DeoptimizationLiteral>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_DeoptimizationLiteral_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_DeoptimizationLiteral_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationLiteral {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut DeoptimizationLiteral, n: usize) {
        if size_of::<DeoptimizationLiteral>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_DeoptimizationLiteral_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_DeoptimizationLiteral_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_fb77 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut Handle_InState_SourceTextModule_5_6, n: usize) {
        if size_of::<*mut Handle_InState_SourceTextModule_5_6>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_fb77_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_fb77_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_0574 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut Handle_InState_SourceTextModule_5_6, n: usize) {
        if size_of::<Handle_InState_SourceTextModule_5_6>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_0574_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_0574_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_Handle_TrustedObject_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut Handle_TrustedObject, n: usize) {
        if size_of::<*mut Handle_TrustedObject>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_Handle_TrustedObject_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_Handle_TrustedObject_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_Handle_TrustedObject {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut Handle_TrustedObject, n: usize) {
        if size_of::<Handle_TrustedObject>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_Handle_TrustedObject_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_Handle_TrustedObject_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_CompressedEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SafepointTableBuilder_CompressedEntry, n: usize) {
        if size_of::<*mut SafepointTableBuilder_CompressedEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_CompressedEntry_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_CompressedEntry_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_CompressedEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SafepointTableBuilder_CompressedEntry, n: usize) {
        if size_of::<SafepointTableBuilder_CompressedEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_CompressedEntry_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_CompressedEntry_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_BasicBlock_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut *mut BasicBlock, n: usize) {
        if size_of::<*mut *mut BasicBlock>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_BasicBlock_ptr_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_BasicBlock_ptr_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_BasicBlock_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut BasicBlock, n: usize) {
        if size_of::<*mut BasicBlock>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_BasicBlock_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_BasicBlock_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_LoopStackEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
        n: usize,
    ) {
        if size_of::<*mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_LoopStackEntry_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_LoopStackEntry_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_LoopStackEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry, n: usize) {
        if size_of::<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_LoopStackEntry_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_LoopStackEntry_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_ExceptionHandler_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut BytecodeGraphBuilder_ExceptionHandler, n: usize) {
        if size_of::<*mut BytecodeGraphBuilder_ExceptionHandler>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_ExceptionHandler_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_ExceptionHandler_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_ExceptionHandler {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut BytecodeGraphBuilder_ExceptionHandler, n: usize) {
        if size_of::<BytecodeGraphBuilder_ExceptionHandler>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_ExceptionHandler_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_ExceptionHandler_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_IteratorsStates_ptr {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
        n: usize,
    ) {
        if size_of::<*mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_IteratorsStates_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_IteratorsStates_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_IteratorsStates {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates, n: usize) {
        if size_of::<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_IteratorsStates_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_IteratorsStates_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_DFSStackEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut ControlEquivalence_DFSStackEntry, n: usize) {
        if size_of::<*mut ControlEquivalence_DFSStackEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_DFSStackEntry_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_DFSStackEntry_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_DFSStackEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut ControlEquivalence_DFSStackEntry, n: usize) {
        if size_of::<ControlEquivalence_DFSStackEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_DFSStackEntry_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_DFSStackEntry_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut *mut DeoptimizationExit, n: usize) {
        if size_of::<*mut *mut DeoptimizationExit>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_DeoptimizationExit_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut DeoptimizationExit, n: usize) {
        if size_of::<*mut DeoptimizationExit>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_DeoptimizationExit_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_91ae7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut EffectGraphReducer_NodeState, n: usize) {
        if size_of::<*mut EffectGraphReducer_NodeState>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_bfd40>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_bfd40;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_4261c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut EffectGraphReducer_NodeState, n: usize) {
        if size_of::<EffectGraphReducer_NodeState>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_NodeState_FreeBlock_fdf2b>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_fdf2b;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_8d5ac {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut GraphReducer_NodeState, n: usize) {
        if size_of::<*mut GraphReducer_NodeState>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_34a9c>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_34a9c;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_bd13e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut GraphReducer_NodeState, n: usize) {
        if size_of::<GraphReducer_NodeState>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_NodeState_FreeBlock_dd9d8>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_dd9d8;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_Node_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut *mut Node, n: usize) {
        if size_of::<*mut *mut Node>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_Node_ptr_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_Node_ptr_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut Node, n: usize) {
        if size_of::<*mut Node>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_Node_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_Node_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_ptr_55bd5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut RepresentationSelector_NodeState, n: usize) {
        if size_of::<*mut RepresentationSelector_NodeState>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_ee93c>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_ee93c;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_NodeState_9628a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut RepresentationSelector_NodeState, n: usize) {
        if size_of::<RepresentationSelector_NodeState>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_NodeState_FreeBlock_dfc78>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_dfc78;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_RpoNumber_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut RpoNumber, n: usize) {
        if size_of::<*mut RpoNumber>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_RpoNumber_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_RpoNumber_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_RpoNumber {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut RpoNumber, n: usize) {
        if size_of::<RpoNumber>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_RpoNumber_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_RpoNumber_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_OpIndex_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut OpIndex, n: usize) {
        if size_of::<*mut OpIndex>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_OpIndex_ptr_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_OpIndex_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_OpIndex {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut OpIndex, n: usize) {
        if size_of::<OpIndex>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_OpIndex_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_OpIndex_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_bool_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_bool_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_d42ce {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_bool_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_bool_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_94731 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_const_ValueNode_ptr_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_4ef00 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_const_ValueNode_ptr_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_const_ValueNode_ptr_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_MapMaskAndOr_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_dcdaa {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_MapMaskAndOr_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_MapMaskAndOr_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_24568 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        n: usize,
    ) {
        if size_of::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_faffd {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
        n: usize,
    ) {
        if size_of::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_OpIndex_VariableData_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_8f521 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_OpIndex_VariableData_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_OpIndex_VariableData_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        n: usize,
    ) {
        if size_of::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_b67b5 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
        n: usize,
    ) {
        if size_of::<turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_8e6a_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_8e6a_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_de640 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_8e6a_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_8e6a_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_Type_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_Type_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_2b7b6 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_Type_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_Type_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_83678 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_ValueNode_ptr_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_2f703 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_ValueNode_ptr_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_ValueNode_ptr_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut FieldValuesTable_SnapshotData, n: usize) {
        if size_of::<*mut FieldValuesTable_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_79755 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut FieldValuesTable_SnapshotData, n: usize) {
        if size_of::<FieldValuesTable_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTable_ValueType_SnapshotData, n: usize) {
        if size_of::<*mut SnapshotTable_ValueType_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl internal_RecyclingZoneAllocator_SnapshotData_c9ef4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTable_ValueType_SnapshotData, n: usize) {
        if size_of::<SnapshotTable_ValueType_SnapshotData>().wrapping_mul(n)
            < size_of::<internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_27d4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_bool_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_bool_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_27d4_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_27d4_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_9251 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_bool_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_bool_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_9251_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_9251_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_b397 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_b397_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_b397_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_b8d8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_const_ValueNode_ptr_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_b8d8_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_b8d8_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_50d9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_MapMaskAndOr_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_50d9_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_50d9_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_53d5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_MapMaskAndOr_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_53d5_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_53d5_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_7aae {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
        n: usize,
    ) {
        if size_of::<*mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_7aae_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_7aae_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_ba6a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1, n: usize) {
        if size_of::<turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_ba6a_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_ba6a_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_e18e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_OpIndex_VariableData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_OpIndex_VariableData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_e18e_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_e18e_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_f1a1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_OpIndex_VariableData, n: usize) {
        if size_of::<SnapshotTableEntry_OpIndex_VariableData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_f1a1_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_f1a1_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_c265 {
    #[inline]
    pub unsafe fn deallocate(
        this: *mut Self,
        p: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
        n: usize,
    ) {
        if size_of::<*mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_c265_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_c265_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_6d78 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, n: usize) {
        if size_of::<turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_6d78_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_6d78_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_5840 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_9c35, n: usize) {
        if size_of::<*mut SnapshotTableEntry_9c35>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_5840_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_5840_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_60cc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_9c35, n: usize) {
        if size_of::<SnapshotTableEntry_9c35>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_60cc_FreeBlock>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_60cc_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_2561 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_Type_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_Type_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_2561_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_2561_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_da3e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_Type_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_Type_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_da3e_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_da3e_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_be82 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_ValueNode_ptr_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_be82_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_be82_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_b59e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_ValueNode_ptr_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_b59e_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_b59e_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_016b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField, n: usize) {
        if size_of::<*mut SnapshotTableEntry_ValueNode_ptr_ObjectField>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_016b_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_016b_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_f760 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_ValueNode_ptr_ObjectField, n: usize) {
        if size_of::<SnapshotTableEntry_ValueNode_ptr_ObjectField>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_f760_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_f760_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_64b1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut SnapshotTableEntry_ValueType_NoKeyData, n: usize) {
        if size_of::<*mut SnapshotTableEntry_ValueType_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_64b1_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_64b1_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_61d1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut SnapshotTableEntry_ValueType_NoKeyData, n: usize) {
        if size_of::<SnapshotTableEntry_ValueType_NoKeyData>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_61d1_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_61d1_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_RegisterInfo_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo, n: usize) {
        if size_of::<*mut *mut BytecodeRegisterOptimizer_RegisterInfo>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_RegisterInfo_ptr_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_RegisterInfo_ptr_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_RegisterInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut BytecodeRegisterOptimizer_RegisterInfo, n: usize) {
        if size_of::<*mut BytecodeRegisterOptimizer_RegisterInfo>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_RegisterInfo_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_RegisterInfo_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_LoopEffects_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut *mut LoopEffects, n: usize) {
        if size_of::<*mut *mut LoopEffects>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_LoopEffects_ptr_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_LoopEffects_ptr_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_LoopEffects_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut LoopEffects, n: usize) {
        if size_of::<*mut LoopEffects>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_LoopEffects_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_LoopEffects_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_HandlerTableEntry_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut *mut MaglevGraphBuilder_HandlerTableEntry, n: usize) {
        if size_of::<*mut MaglevGraphBuilder_HandlerTableEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_HandlerTableEntry_ptr_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_HandlerTableEntry_ptr_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

impl RecyclingZoneAllocator_HandlerTableEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut MaglevGraphBuilder_HandlerTableEntry, n: usize) {
        if size_of::<MaglevGraphBuilder_HandlerTableEntry>().wrapping_mul(n)
            < size_of::<RecyclingZoneAllocator_HandlerTableEntry_FreeBlock>()
        {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            let new_free_block = p as *mut RecyclingZoneAllocator_HandlerTableEntry_FreeBlock;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_i32_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_i32_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_i32_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_i32_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_9cb8_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_9cb8_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_120f_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_120f_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_usize_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_usize_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_usize_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_usize_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationLiteral_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_DeoptimizationLiteral_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationLiteral_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_DeoptimizationLiteral_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_fb77_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_fb77_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_0574_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_0574_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Handle_TrustedObject_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_Handle_TrustedObject_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Handle_TrustedObject_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_Handle_TrustedObject_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_CompressedEntry_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_CompressedEntry_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_CompressedEntry_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_CompressedEntry_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_BasicBlock_ptr_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_BasicBlock_ptr_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_BasicBlock_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_BasicBlock_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopStackEntry_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_LoopStackEntry_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopStackEntry_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_LoopStackEntry_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ExceptionHandler_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_ExceptionHandler_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ExceptionHandler_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_ExceptionHandler_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_IteratorsStates_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_IteratorsStates_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_IteratorsStates_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_IteratorsStates_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DFSStackEntry_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_DFSStackEntry_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DFSStackEntry_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_DFSStackEntry_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_DeoptimizationExit_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_DeoptimizationExit_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_bfd40 {
    pub next: *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_bfd40,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_FreeBlock_fdf2b {
    pub next: *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_fdf2b,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_34a9c {
    pub next: *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_34a9c,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_FreeBlock_dd9d8 {
    pub next: *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_dd9d8,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Node_ptr_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_Node_ptr_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_Node_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_Node_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_ee93c {
    pub next: *mut internal_RecyclingZoneAllocator_NodeState_ptr_FreeBlock_ee93c,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_NodeState_FreeBlock_dfc78 {
    pub next: *mut internal_RecyclingZoneAllocator_NodeState_FreeBlock_dfc78,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RpoNumber_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_RpoNumber_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RpoNumber_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_RpoNumber_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_OpIndex_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_OpIndex_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_OpIndex_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_OpIndex_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0 {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be {
    pub next: *mut internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_27d4_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_27d4_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_9251_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_9251_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_b397_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_b397_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_b8d8_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_b8d8_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_50d9_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_50d9_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_53d5_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_53d5_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_7aae_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_7aae_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_ba6a_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_ba6a_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_e18e_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_e18e_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_f1a1_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_f1a1_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_c265_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_c265_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_6d78_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_6d78_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_5840_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_5840_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_60cc_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_60cc_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_2561_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_2561_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_da3e_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_da3e_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_be82_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_be82_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_b59e_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_b59e_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_016b_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_016b_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_f760_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_f760_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_64b1_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_64b1_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_61d1_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_61d1_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RegisterInfo_ptr_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_RegisterInfo_ptr_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_RegisterInfo_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_RegisterInfo_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopEffects_ptr_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_LoopEffects_ptr_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_LoopEffects_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_LoopEffects_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_HandlerTableEntry_ptr_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_HandlerTableEntry_ptr_FreeBlock,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_HandlerTableEntry_FreeBlock {
    pub next: *mut RecyclingZoneAllocator_HandlerTableEntry_FreeBlock,
    pub size: usize,
}

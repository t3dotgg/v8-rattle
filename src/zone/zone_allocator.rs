// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-allocator.h

use crate::lib::__hash_table::__hash_node;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr___tree_node_c55ed};
use crate::lib::__utility::pair::{
    pair, pair_0776, pair_1640, pair_265f, pair_6a94, pair_82de, pair_Node_ptr_ZoneCompactSet_MapRef,
    pair_Node_ptr_b17a, pair_Node_ptr_d203, pair_a2f2, pair_const_MapRef_ZoneVector_MapRef, pair_const_Node_ptr_e8ba,
    pair_const_OpIndex_99ac, pair_const_OpIndex_dd4e, pair_const_RpoNumber_2ac4, pair_const_Vector_const_u32_Tree_ptr,
    pair_const_i32_71f1, pair_const_i32_Variable, pair_const_i32_cecd, pair_const_pair_i32_i8_Node_ptr,
    pair_const_pair_isize_i8_Node_ptr, pair_const_u32_4915, pair_const_u32_acfb, pair_const_u32_e47d, pair_e2bc,
    pair_fa6c,
};
use crate::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
use crate::opaque::{
    __hash_value_type_FunctionSig_ModuleTypeIndex, __hash_value_type_Handle_Module_a137,
    __hash_value_type_Handle_String__Handle_Object, __hash_value_type_Node_ptr_ZoneVector_Node_ptr,
    __hash_value_type_OpIndex_6812, __hash_value_type_OpIndex_ZoneVector_PackNode_ptr,
    __hash_value_type_RpoNumber_ZoneVector_Record, __hash_value_type_i32_948b, __hash_value_type_i32_Variable,
    __hash_value_type_pair_i32_i8_Node_ptr, __hash_value_type_pair_isize_i8_Node_ptr,
    __hash_value_type_u32_ZoneList_CharacterRange_ptr, __value_type_5775, __value_type_9c3c,
    __value_type_Capture_ptr_ZoneList_i32_ptr, __value_type_MapRef_ZoneVector_MapRef, __value_type_Node_ptr_1ca8,
    __value_type_Node_ptr_ZoneCompactSet_MapRef, __value_type_Node_ptr_ZoneVector_Node_ptr, __value_type_Node_ptr_ebf7,
    __value_type_Vector_const_u32_Tree_ptr, __value_type_a3a9, __value_type_i32_216e,
    __value_type_pair_Node_ptr_usize_NodeWithType, __value_type_u32_Vector_InliningTree_ptr, __value_type_u32_f1ab,
};
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_Entry};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{AllocatedOperand, Constant, Instruction, InstructionOperand, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector::{
    InstructionSelector_CachedStateValues, InstructionSelector_FrameStateInput,
};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, LiveRange, RegisterAllocationData_PhiMapValue,
    TopLevelLiveRange, UsePosition,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, PendingAssessment, RegisterAllocatorVerifier_DelayedAssessments,
};
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilder_Environment;
use crate::src::compiler::code_assembler::CodeAssemblerVariable_Impl;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::{Variable, VariableTracker_State, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristic_Candidate;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, KeyData, MapMaskAndOr, MemoryAddress};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_LoopInfo;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::IterationCount;
use crate::src::compiler::turboshaft::operations::{AllocateOp, LoadOp, Operation, Simd128ReplaceLaneOp, VariableData};
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, NoKeyData, SnapshotTableKey_MapMaskAndOr_NoKeyData, SnapshotTableKey_ValueNode_ptr_NoKeyData,
    SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData,
    SnapshotTableKey_const_ValueNode_ptr_NoKeyData, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_13633,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f_Deduplicator;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::handles::handles::Handle_FixedUInt16Array;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
use crate::src::maglev::maglev_ir::{
    Field, Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    LoadTaggedField, NodeBase, Phi, PropertyKey, RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant,
    Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckEliminationProcessor_BoundsCheckInfo;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::roots::roots::RootIndex;
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{
    SmallZoneVector_InlinedAllocation_ptr_2, ZoneMap_i32_BasicBlock_ptr, ZoneUnorderedSet_InlinedAllocation_ptr,
    ZoneVector_pair_Phi_ptr_Key,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator<T> {
    pub zone_: *mut Zone,
    pub _of: std::marker::PhantomData<T>,
}

pub type ZoneAllocator_AlignedType_8 = ZoneAllocator<AlignedType<8, *mut rt::c_void>>;

pub type ZoneAllocator_8810 = ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>;

pub type ZoneAllocator_a6c9 = ZoneAllocator<__hash_node<*const Operation, *const Operation>>;

pub type ZoneAllocator_f9a1 = ZoneAllocator<__hash_node<__hash_value_type_i32_948b, pair_const_i32_71f1>>;

pub type ZoneAllocator_8b22 = ZoneAllocator<__hash_node<__hash_value_type_i32_Variable, pair_const_i32_Variable>>;

pub type ZoneAllocator_2a6a =
    ZoneAllocator<__hash_node<__hash_value_type_pair_i32_i8_Node_ptr, pair_const_pair_i32_i8_Node_ptr>>;

pub type ZoneAllocator_9d05 =
    ZoneAllocator<__hash_node<__hash_value_type_pair_isize_i8_Node_ptr, pair_const_pair_isize_i8_Node_ptr>>;

pub type ZoneAllocator_65ab =
    ZoneAllocator<__hash_node<__hash_value_type_u32_ZoneList_CharacterRange_ptr, pair_const_u32_acfb>>;

pub type ZoneAllocator_722a = ZoneAllocator<__hash_node<__hash_value_type_Handle_Module_a137, pair_0776>>;

pub type ZoneAllocator_19d4 = ZoneAllocator<__hash_node<__hash_value_type_Handle_String__Handle_Object, pair_1640>>;

pub type ZoneAllocator_3017 = ZoneAllocator<__hash_node<__hash_value_type_FunctionSig_ModuleTypeIndex, pair_82de>>;

pub type ZoneAllocator_f300 =
    ZoneAllocator<__hash_node<__hash_value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>>;

pub type ZoneAllocator_0bbb =
    ZoneAllocator<__hash_node<__hash_value_type_RpoNumber_ZoneVector_Record, pair_const_RpoNumber_2ac4>>;

pub type ZoneAllocator_1438 =
    ZoneAllocator<__hash_node<__hash_value_type_OpIndex_ZoneVector_PackNode_ptr, pair_const_OpIndex_99ac>>;

pub type ZoneAllocator_93a8 = ZoneAllocator<__hash_node<__hash_value_type_OpIndex_6812, pair_const_OpIndex_dd4e>>;

pub type ZoneAllocator___hash_node_Node_ptr_void_ptr = ZoneAllocator<__hash_node<*mut Node, *mut Node>>;

pub type ZoneAllocator___hash_node_OpIndex_void_ptr = ZoneAllocator<__hash_node<OpIndex, OpIndex>>;

pub type ZoneAllocator_a534 = ZoneAllocator<__hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>;

pub type ZoneAllocator_1edb = ZoneAllocator<
    __Cr___tree_node_c55ed<
        *const SourceTextModuleDescriptor_AstModuleRequest,
        *const SourceTextModuleDescriptor_AstModuleRequest,
    >,
>;

pub type ZoneAllocator_1476 = ZoneAllocator<__Cr___tree_node_c55ed<*const Block, *const Block>>;

pub type ZoneAllocator___tree_node_i32_void_ptr = ZoneAllocator<__Cr___tree_node_51565<i32, i32>>;

pub type ZoneAllocator_d8d9 = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>>;

pub type ZoneAllocator_3cfb = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_i32_216e, pair_const_i32_cecd>>;

pub type ZoneAllocator_17cb = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_a3a9, pair_265f>>;

pub type ZoneAllocator_a8b5 =
    ZoneAllocator<__Cr___tree_node_c55ed<__value_type_pair_Node_ptr_usize_NodeWithType, pair_a2f2>>;

pub type ZoneAllocator_1244 = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_5775, pair_fa6c>>;

pub type ZoneAllocator_7cd5 =
    ZoneAllocator<__Cr___tree_node_c55ed<__value_type_u32_Vector_InliningTree_ptr, pair_const_u32_e47d>>;

pub type ZoneAllocator_87f0 = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_u32_f1ab, pair_const_u32_4915>>;

pub type ZoneAllocator_2195 =
    ZoneAllocator<__Cr___tree_node_c55ed<__value_type_Vector_const_u32_Tree_ptr, pair_const_Vector_const_u32_Tree_ptr>>;

pub type ZoneAllocator_256d =
    ZoneAllocator<__Cr___tree_node_c55ed<__value_type_MapRef_ZoneVector_MapRef, pair_const_MapRef_ZoneVector_MapRef>>;

pub type ZoneAllocator_92ec = ZoneAllocator<
    __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
>;

pub type ZoneAllocator_db9e =
    ZoneAllocator<__Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>>;

pub type ZoneAllocator_beba = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_Node_ptr_1ca8, pair_Node_ptr_b17a>>;

pub type ZoneAllocator_5c99 = ZoneAllocator<__Cr___tree_node_c55ed<__value_type_Node_ptr_ebf7, pair_Node_ptr_d203>>;

pub type ZoneAllocator_2b9a =
    ZoneAllocator<__Cr___tree_node_c55ed<__value_type_Capture_ptr_ZoneList_i32_ptr, pair_6a94>>;

pub type ZoneAllocator_a2fb = ZoneAllocator<__Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>>;

pub type ZoneAllocator___tree_node_u32_void_ptr = ZoneAllocator<__Cr___tree_node_51565<u32, u32>>;

pub type ZoneAllocator___tree_node_Impl_ptr_void_ptr =
    ZoneAllocator<__Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>>;

pub type ZoneAllocator_ddaf = ZoneAllocator<__Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>;

pub type ZoneAllocator___tree_node_Candidate_void_ptr =
    ZoneAllocator<__Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>>;

pub type ZoneAllocator_eed1 = ZoneAllocator<__Cr___tree_node_c55ed<*mut LiveRange, *mut LiveRange>>;

pub type ZoneAllocator___tree_node_Node_ptr_void_ptr = ZoneAllocator<__Cr___tree_node_c55ed<*mut Node, *mut Node>>;

pub type ZoneAllocator___tree_node_RpoNumber_void_ptr = ZoneAllocator<__Cr___tree_node_51565<RpoNumber, RpoNumber>>;

pub type ZoneAllocator___tree_node_OpIndex_void_ptr = ZoneAllocator<__Cr___tree_node_51565<OpIndex, OpIndex>>;

pub type ZoneAllocator_4ad9 = ZoneAllocator<__Cr___tree_node_c55ed<*mut InlinedAllocation, *mut InlinedAllocation>>;

pub type ZoneAllocator___tree_node_PropertyKey_void_ptr =
    ZoneAllocator<__Cr___tree_node_c55ed<PropertyKey, PropertyKey>>;

pub type ZoneAllocator_b107 = ZoneAllocator<__Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>>;

pub type ZoneAllocator_pair_const_f64_u32 = ZoneAllocator<pair<f64, u32>>;

pub type ZoneAllocator_pair_const_i32_OsrScopeState =
    ZoneAllocator<pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState>>;

pub type ZoneAllocator_pair_const_i32_i32 = ZoneAllocator<pair<i32, i32>>;

pub type ZoneAllocator_pair_const_i32_u32 = ZoneAllocator<pair<i32, u32>>;

pub type ZoneAllocator_6874 = ZoneAllocator<pair<i32, *mut ZoneMap_i32_BasicBlock_ptr>>;

pub type ZoneAllocator_pair_const_i32_BasicBlock_ptr = ZoneAllocator<pair<i32, *mut BasicBlock>>;

pub type ZoneAllocator_pair_const_i32_Environment_ptr = ZoneAllocator<pair<i32, *mut BytecodeGraphBuilder_Environment>>;

pub type ZoneAllocator_pair_const_i32_Constant = ZoneAllocator<pair<i32, Constant>>;

pub type ZoneAllocator_04bd = ZoneAllocator<pair<i32, *mut InductionVariable>>;

pub type ZoneAllocator_b000 = ZoneAllocator<pair<i32, *mut InstructionScheduler_ScheduleGraphNode>>;

pub type ZoneAllocator_pair_const_i32_Node_ptr = ZoneAllocator<pair<i32, *mut Node>>;

pub type ZoneAllocator_pair_const_i32_PhiMapValue_ptr =
    ZoneAllocator<pair<i32, *mut RegisterAllocationData_PhiMapValue>>;

pub type ZoneAllocator_6171 = ZoneAllocator<pair<i32, SnapshotTableKey_const_ValueNode_ptr_NoKeyData>>;

pub type ZoneAllocator_pair_const_i32_ContextScopeInfo = ZoneAllocator<pair<i32, ContextScopeInfo>>;

pub type ZoneAllocator_pair_const_i32_Int32Constant_ptr = ZoneAllocator<pair<i32, *mut Int32Constant>>;

pub type ZoneAllocator_pair_const_i32_SmiConstant_ptr = ZoneAllocator<pair<i32, *mut SmiConstant>>;

pub type ZoneAllocator_a1d1 = ZoneAllocator<pair<i32, *mut TaggedIndexConstant>>;

pub type ZoneAllocator_pair_const_isize_Node_ptr = ZoneAllocator<pair<isize, *mut Node>>;

pub type ZoneAllocator_808d = ZoneAllocator<pair<isize, *mut IntPtrConstant>>;

pub type ZoneAllocator_e599 = ZoneAllocator<pair<tuple_SlotKind_i32_const_void_ptr, i32>>;

pub type ZoneAllocator_5891 = ZoneAllocator<pair<tuple_ValueNode_ptr_i32, *mut crate::src::maglev::maglev_ir::Node>>;

pub type ZoneAllocator_pair_const_u32_bool = ZoneAllocator<pair<u32, bool>>;

pub type ZoneAllocator_pair_const_u32_i32 = ZoneAllocator<pair<u32, i32>>;

pub type ZoneAllocator_pair_const_u32_u32 = ZoneAllocator<pair<u32, u32>>;

pub type ZoneAllocator_d443 = ZoneAllocator<pair<u32, Handle_FixedUInt16Array>>;

pub type ZoneAllocator_8b99 = ZoneAllocator<pair<u32, *mut NodeObservation>>;

pub type ZoneAllocator_pair_const_u32_State = ZoneAllocator<pair<u32, VariableTracker_State>>;

pub type ZoneAllocator_pair_const_u32_VirtualObject_ptr = ZoneAllocator<pair<u32, *mut VirtualObject>>;

pub type ZoneAllocator_70a8 = ZoneAllocator<pair<u32, *mut Uint32Constant>>;

pub type ZoneAllocator_pair_const_u32_MovableLabel = ZoneAllocator<pair<u32, MovableLabel>>;

pub type ZoneAllocator_94c0 = ZoneAllocator<pair<usize, *mut Float64Constant>>;

pub type ZoneAllocator_5099 = ZoneAllocator<pair<usize, *mut HeapConstant>>;

pub type ZoneAllocator_9c54 = ZoneAllocator<pair<usize, *mut HoleyFloat64Constant>>;

pub type ZoneAllocator_5c3c = ZoneAllocator<pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>>;

pub type ZoneAllocator_pair_const_AstRawString_ptr_i32 = ZoneAllocator<pair<*const AstRawString, i32>>;

pub type ZoneAllocator_523c = ZoneAllocator<pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>>;

pub type ZoneAllocator_8e0b = ZoneAllocator<pair<RootIndex, *mut RootConstant>>;

pub type ZoneAllocator_pair_const_Tagged_Smi_u32 = ZoneAllocator<pair<Tagged_Smi, u32>>;

pub type ZoneAllocator_pair_const_MoveKey_Dummy = ZoneAllocator<pair<MoveKey, MoveOptimizer_MigrateMoves_Dummy>>;

pub type ZoneAllocator_pair_const_MoveKey_usize = ZoneAllocator<pair<MoveKey, usize>>;

pub type ZoneAllocator_85a7 = ZoneAllocator<pair<FeedbackSource, *const ProcessedFeedback>>;

pub type ZoneAllocator_415e = ZoneAllocator<pair<HeapObjectRef, *mut HeapConstant>>;

pub type ZoneAllocator_4765 = ZoneAllocator<pair<HeapObjectRef, *mut TrustedConstant>>;

pub type ZoneAllocator_3628 = ZoneAllocator<pair<*const Instruction, SourcePosition>>;

pub type ZoneAllocator_c355 = ZoneAllocator<pair<InstructionOperand, i32>>;

pub type ZoneAllocator_62fd = ZoneAllocator<pair<InstructionOperand, *mut Assessment>>;

pub type ZoneAllocator_f9ef =
    ZoneAllocator<pair<InstructionSelector_FrameStateInput, *mut InstructionSelector_CachedStateValues>>;

pub type ZoneAllocator_355f = ZoneAllocator<*mut pair<*const PendingAssessment, i32>>;

pub type ZoneAllocator_ed19 = ZoneAllocator<pair<*const PendingAssessment, i32>>;

pub type ZoneAllocator_5c1b = ZoneAllocator<pair<PropertyAccessTarget, PropertyAccessInfo>>;

pub type ZoneAllocator_3cb0 = ZoneAllocator<pair<RpoNumber, *mut BlockAssessments>>;

pub type ZoneAllocator_8e37 = ZoneAllocator<pair<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments>>;

pub type ZoneAllocator_pair_const_Variable_Node_ptr = ZoneAllocator<pair<Variable, *mut Node>>;

pub type ZoneAllocator_6e76 = ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>;

pub type ZoneAllocator_pair_const_AllocateOp_ptr_u32 = ZoneAllocator<pair<*const AllocateOp, u32>>;

pub type ZoneAllocator_7d2d = ZoneAllocator<pair<*const Block, IterationCount>>;

pub type ZoneAllocator_pair_const_Block_ptr_LoopInfo = ZoneAllocator<pair<*const Block, LoopFinder_LoopInfo>>;

pub type ZoneAllocator_819b = ZoneAllocator<pair<*const LoadOp, *const Simd128ReplaceLaneOp>>;

pub type ZoneAllocator_93c7 = ZoneAllocator<pair<MemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>>;

pub type ZoneAllocator_pair_const_OpIndex_usize = ZoneAllocator<pair<OpIndex, usize>>;

pub type internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9 = ZoneAllocator<pair<OpIndex, BaseData>>;

pub type ZoneAllocator_pair_const_OpIndex_BlockIndex = ZoneAllocator<pair<OpIndex, BlockIndex>>;

pub type ZoneAllocator_pair_const_OpIndex_PackNode_ptr = ZoneAllocator<pair<OpIndex, *mut PackNode>>;

pub type ZoneAllocator_5e4d = ZoneAllocator<pair<OpIndex, SnapshotTableKey_bool_NoKeyData>>;

pub type ZoneAllocator_9cbb = ZoneAllocator<pair<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData>>;

pub type ZoneAllocator_6244 = ZoneAllocator<pair<OpIndex, SnapshotTableKey_ValueType_NoKeyData>>;

pub type ZoneAllocator_3338 = ZoneAllocator<pair<OpIndex, *mut StringEscapeAnalysisReducer_6c3f_Deduplicator>>;

pub type internal_ZoneAllocator_pair_const_OpIndex_BaseData_ca22f =
    ZoneAllocator<pair<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseData>>;

pub type ZoneAllocator_pair_const_OpIndex_ValueType = ZoneAllocator<pair<OpIndex, ValueType>>;

pub type ZoneAllocator_8101 = ZoneAllocator<pair<*const Simd128ReplaceLaneOp, OpIndex>>;

pub type ZoneAllocator_2d93 = ZoneAllocator<pair<WasmMemoryAddress, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>>;

pub type ZoneAllocator_4cc7 = ZoneAllocator<
    pair<
        *const crate::src::maglev::maglev_basic_block::BasicBlock,
        *const crate::src::maglev::maglev_basic_block::BasicBlock,
    >,
>;

pub type ZoneAllocator_7777 =
    ZoneAllocator<pair<*const crate::src::maglev::maglev_basic_block::BasicBlock, *mut Block>>;

pub type ZoneAllocator_pair_const_NodeBase_ptr_OpIndex = ZoneAllocator<pair<*const NodeBase, OpIndex>>;

pub type ZoneAllocator_pair_const_ObjectField_Key = ZoneAllocator<pair<ObjectField, Key>>;

pub type ZoneAllocator_70c4 = ZoneAllocator<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>;

pub type ZoneAllocator_6b34 = ZoneAllocator<pair<*mut BasicBlock, *mut Node>>;

pub type ZoneAllocator_fa75 = ZoneAllocator<pair<*mut InstructionOperand, *mut UsePosition>>;

pub type ZoneAllocator_pair_const_Node_ptr_bool = ZoneAllocator<pair<*mut Node, bool>>;

pub type ZoneAllocator_pair_const_Node_ptr_i32 = ZoneAllocator<pair<*mut Node, i32>>;

pub type internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_3214d =
    ZoneAllocator<pair<*mut Node, CsaLoadElimination_FieldInfo>>;

pub type internal_ZoneAllocator_pair_const_Node_ptr_FieldInfo_d0dfd =
    ZoneAllocator<pair<*mut Node, LoadElimination_FieldInfo>>;

pub type ZoneAllocator_eaf6 = ZoneAllocator<pair<*mut Node, WasmLoadElimination_FieldOrElementValue>>;

pub type ZoneAllocator_6d3c =
    ZoneAllocator<pair<*mut TopLevelLiveRange, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy>>;

pub type ZoneAllocator_ff56 =
    ZoneAllocator<pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>>;

pub type ZoneAllocator_e7ae = ZoneAllocator<pair<*mut TopLevelLiveRange, i32>>;

pub type ZoneAllocator_b844 = ZoneAllocator<pair<*mut TopLevelLiveRange, *mut AllocatedOperand>>;

pub type ZoneAllocator_pair_const_Block_ptr_BlockPhis =
    ZoneAllocator<pair<*mut Block, TurboshaftGraphBuildingInterface_BlockPhis>>;

pub type ZoneAllocator_7189 =
    ZoneAllocator<pair<*mut crate::src::maglev::maglev_basic_block::BasicBlock, *mut ZoneVector_pair_Phi_ptr_Key>>;

pub type ZoneAllocator_5449 = ZoneAllocator<
    pair<
        *mut crate::src::maglev::maglev_basic_block::BasicBlock,
        *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    >,
>;

pub type ZoneAllocator_399b = ZoneAllocator<pair<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2>>;

pub type ZoneAllocator_3b55 = ZoneAllocator<pair<*mut InlinedAllocation, *mut ZoneUnorderedSet_InlinedAllocation_ptr>>;

pub type ZoneAllocator_eebc =
    ZoneAllocator<pair<*mut InlinedAllocation, *mut crate::src::maglev::maglev_basic_block::BasicBlock>>;

pub type ZoneAllocator_1b93 = ZoneAllocator<pair<*mut InlinedAllocation, i32>>;

pub type ZoneAllocator_2516 = ZoneAllocator<pair<*mut LoadTaggedField, *mut ValueNode>>;

pub type ZoneAllocator_f68d = ZoneAllocator<pair<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData>>;

pub type ZoneAllocator_pair_const_Phi_ptr_Phi_ptr = ZoneAllocator<pair<*mut Phi, *mut Phi>>;

pub type ZoneAllocator_pair_ValueNode_ptr_Field = ZoneAllocator<pair<*mut ValueNode, Field>>;

pub type ZoneAllocator_pair_const_ValueNode_ptr_isize = ZoneAllocator<pair<*mut ValueNode, isize>>;

pub type ZoneAllocator_40c4 =
    ZoneAllocator<pair<*mut ValueNode, *mut crate::src::maglev::maglev_basic_block::BasicBlock>>;

pub type ZoneAllocator_039b = ZoneAllocator<pair<*mut ValueNode, BoundsCheckEliminationProcessor_BoundsCheckInfo>>;

pub type ZoneAllocator_pair_const_ValueNode_ptr_Range = ZoneAllocator<pair<*mut ValueNode, Range>>;

pub type ZoneAllocator_3672 = ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>;

pub type ZoneAllocator_Tagged_SourceTextModule =
    ZoneAllocator<internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneAllocator_SnapshotData_ptr_3273a = ZoneAllocator<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type internal_ZoneAllocator_SnapshotData_4ea8c = ZoneAllocator<
    SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type internal_ZoneAllocator_SnapshotData_ptr_f74eb =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_83ced = ZoneAllocator<SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_ed886 =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_f8425 =
    ZoneAllocator<SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneAllocator_SnapshotData_ptr_a532d =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneAllocator_SnapshotData_d3da9 =
    ZoneAllocator<SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_0dc89 = ZoneAllocator<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_3d5ba = ZoneAllocator<SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_d14e3 =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_3ff5d = ZoneAllocator<SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_83857 =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_ZoneAllocator_SnapshotData_e5487 = ZoneAllocator<SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_58abb =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_ZoneAllocator_SnapshotData_7d3bd = ZoneAllocator<SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_f5f0a = ZoneAllocator<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_ZoneAllocator_SnapshotData_baff9 = ZoneAllocator<
    SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_ZoneAllocator_SnapshotData_ptr_e48c2 =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_46821 =
    ZoneAllocator<SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_66755 =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_47d44 = ZoneAllocator<SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_38fea =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_1456b =
    ZoneAllocator<SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_1e1ee =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_ZoneAllocator_SnapshotData_3346e =
    ZoneAllocator<SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_ZoneAllocator_SnapshotData_ptr_9e8ac =
    ZoneAllocator<*mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

pub type internal_ZoneAllocator_SnapshotData_7338b = ZoneAllocator<SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocator_46c4 = ZoneAllocator<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type ZoneAllocator_SnapshotTableEntry_bool_KeyData = ZoneAllocator<
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type ZoneAllocator_SnapshotTableEntry_i32_Data_ptr =
    ZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocator_SnapshotTableEntry_i32_Data =
    ZoneAllocator<turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type ZoneAllocator_6d49 = ZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type ZoneAllocator_0392 = ZoneAllocator<turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type ZoneAllocator_47ce = ZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type ZoneAllocator_8d8e = ZoneAllocator<turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type ZoneAllocator_8c0e = ZoneAllocator<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type ZoneAllocator_0fba = ZoneAllocator<
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type ZoneAllocator_cf31 =
    ZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneAllocator_5ca6 =
    ZoneAllocator<turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneAllocator_8b9d = ZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

pub type ZoneAllocator_dcd0 = ZoneAllocator<turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

impl<T: Copy> ZoneAllocator<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_T<U: Copy>(other: ZoneAllocator<U>) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut T { Zone::AllocateArray::<T>((*this).zone_, length) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.zone_ == other.zone_ }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone_ }
}

/// A recycling zone allocator maintains a free list of deallocated chunks
/// to reuse on subsequent allocations. The free list management is purposely
/// very simple and works best for data-structures which regularly allocate and
/// free blocks of similar sized memory (such as std::deque).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator<T> {
    pub base: ZoneAllocator<T>,
    pub free_list_: *mut RecyclingZoneAllocator_FreeBlock<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type RecyclingZoneAllocator___tree_node_i32_void_ptr = RecyclingZoneAllocator<__Cr___tree_node_51565<i32, i32>>;

pub type RecyclingZoneAllocator_9cb8 = RecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>;

pub type RecyclingZoneAllocator_120f = RecyclingZoneAllocator<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861 = RecyclingZoneAllocator<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_afc60 = RecyclingZoneAllocator<
    SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_0ad03 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_d42ce =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_94731 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_4ef00 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_c6dd6 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_c3ea9 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_35bbb =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_dcdaa =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_24568 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_faffd =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_2f5c0 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_8f521 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_6a9c1 = RecyclingZoneAllocator<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_RecyclingZoneAllocator_SnapshotData_b67b5 = RecyclingZoneAllocator<
    SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_9183e =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_de640 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_d7830 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_2b7b6 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_83678 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_2f703 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_26d2d =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_79755 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_1a5d7 =
    RecyclingZoneAllocator<*mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_c9ef4 =
    RecyclingZoneAllocator<SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_d769 = RecyclingZoneAllocator<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData = RecyclingZoneAllocator<
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr =
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_SnapshotTableEntry_i32_Data =
    RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type RecyclingZoneAllocator_7aae =
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type RecyclingZoneAllocator_ba6a = RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type RecyclingZoneAllocator_e18e =
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type RecyclingZoneAllocator_f1a1 =
    RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type RecyclingZoneAllocator_c265 = RecyclingZoneAllocator<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type RecyclingZoneAllocator_6d78 = RecyclingZoneAllocator<
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type RecyclingZoneAllocator_5840 =
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocator_60cc =
    RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocator_016b =
    RecyclingZoneAllocator<*mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

pub type RecyclingZoneAllocator_f760 =
    RecyclingZoneAllocator<turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

impl<T: Copy> RecyclingZoneAllocator<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator::<T>::new(zone),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_FreeBlock<T>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_T<U: Copy>(other: RecyclingZoneAllocator<U>) -> Self {
        Self {
            base: ZoneAllocator::<T>::new_T::<U>(other.base),
            free_list_: std::ptr::null_mut::<RecyclingZoneAllocator_FreeBlock<T>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut T {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list_.is_null() && (*(*this).free_list_).size >= n {
            let return_val = (*this).free_list_ as *mut T;
            (*this).free_list_ = (*(*this).free_list_).next;
            return return_val;
        }
        ZoneAllocator::<T>::allocate(this as *mut ZoneAllocator<T>, n)
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut T, n: usize) {
        if size_of::<T>().wrapping_mul(n) < size_of::<RecyclingZoneAllocator_FreeBlock<T>>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list_.is_null() || (*(*this).free_list_).size <= n {
            // Store the free-list within the block being deallocated.
            let new_free_block = p as *mut RecyclingZoneAllocator_FreeBlock<T>;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list_;
            (*this).free_list_ = new_free_block;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator_FreeBlock<T> {
    pub next: *mut RecyclingZoneAllocator_FreeBlock<T>,
    pub size: usize,
    pub _of: std::marker::PhantomData<T>,
}

pub type RecyclingZoneAllocator___tree_node_i32_void_ptr_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<__Cr___tree_node_51565<i32, i32>>;

pub type RecyclingZoneAllocator_9cb8_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<*mut pair<*const PendingAssessment, i32>>;

pub type RecyclingZoneAllocator_120f_FreeBlock = RecyclingZoneAllocator_FreeBlock<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_b519e = RecyclingZoneAllocator_FreeBlock<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_1d722 = RecyclingZoneAllocator_FreeBlock<
    SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_305c6 =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_244e1 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_cecfa =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_2e276 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_000da = RecyclingZoneAllocator_FreeBlock<
    *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0d662 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_48e7e =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_43942 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_8849e =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_90dd1 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_9bc86 =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_aafd4 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_675d5 =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_54f76 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_95093 = RecyclingZoneAllocator_FreeBlock<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_5093e = RecyclingZoneAllocator_FreeBlock<
    SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_af658 =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_d425d =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_e666d =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_da230 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_daf4b =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_0a935 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_13559 =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_92d70 =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_ptr_FreeBlock_964b0 =
    RecyclingZoneAllocator_FreeBlock<*mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

pub type internal_RecyclingZoneAllocator_SnapshotData_FreeBlock_336be =
    RecyclingZoneAllocator_FreeBlock<SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_d769_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>,
>;

pub type RecyclingZoneAllocator_7aae_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type RecyclingZoneAllocator_ba6a_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type RecyclingZoneAllocator_e18e_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type RecyclingZoneAllocator_f1a1_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type RecyclingZoneAllocator_c265_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type RecyclingZoneAllocator_6d78_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type RecyclingZoneAllocator_5840_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type RecyclingZoneAllocator_60cc_FreeBlock = RecyclingZoneAllocator_FreeBlock<
    turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type RecyclingZoneAllocator_016b_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<*mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

pub type RecyclingZoneAllocator_f760_FreeBlock =
    RecyclingZoneAllocator_FreeBlock<turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

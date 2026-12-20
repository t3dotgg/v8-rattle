// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_T_315_943d9;
use crate::lib::__algorithm::lexicographical_compare::lexicographical_compare_const_u16_ptr_const_u16_ptr;
use crate::lib::__functional::operations::{
    __Cr_equal_to_7c429, __Cr_less_755af, equal_to_Tagged_SourceTextModule, equal_to_pair_OpIndex_i32,
    equal_to_pair_i32_i8, equal_to_pair_isize_i8, less_pair_Node_ptr_usize,
};
use crate::lib::__hash_table::__Cr___hash_table_51e7d;
use crate::lib::__iterator::reverse_iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_4c2e};
use crate::lib::__tree::{
    __Cr___tree_07227, __Cr___tree_node_51565, __Cr___tree_node_c55ed, __tree___tree_deleter,
    __tree_node_Handle_SourceTextModule_void_ptr, __tree_node_StoreLoadInfo_StoreOp_void_ptr, __tree_node_destructor,
};
use crate::lib::__utility::pair::{
    pair, pair_1028, pair_BasicBlock_ptr_MaybeSnapshot, pair_DeoptFrame_ptr_pair_Register_i32,
    pair_NodeBase_ptr_Snapshot, pair_Variable_OpIndex, pair_const_BlockIndex_035c,
    pair_const_OpIndex_ZoneVector_OpIndex, pair_const_V_String__c781, pair_const_i32_9ae8,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::deque::__Cr_deque_ed089;
use crate::lib::forward_list::{__Cr___forward_list_base_a0fe7, forward_list};
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::{__Cr_list_d117f, __list_node, list_BFEntry_ZoneAllocator_BFEntry};
use crate::lib::map::{
    __Cr_map_70abd, __map_value_compare, map_Node_ptr_06b6, map_Node_ptr_30b0, map_Node_ptr_33f9,
    map_ValueNode_ptr_6f3b, map_i32_i32_less_i32_9142, multimap_c7b2,
};
use crate::lib::queue::{priority_queue_64cc, queue};
use crate::lib::set::{multiset_LiveRange_ptr_9b38, set, set_const_Block_ptr_0a45};
use crate::lib::stack::stack;
use crate::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
use crate::lib::unordered_map::{__Cr_unordered_map_7b685, unordered_map_c5d1};
use crate::lib::unordered_set::unordered_set;
use crate::opaque::{SharedFlagTag, __value_type};
use crate::src::ast::ast::{
    ArrayLiteralBoilerplateBuilder, Call, ClassLiteral, ConditionalChain_ConditionalChainEntry, Expression,
    FunctionLiteral, GetTemplateObject, NaryOperation_NaryOperationEntry, NativeFunctionLiteral,
    ObjectLiteralBoilerplateBuilder,
};
use crate::src::ast::ast_source_ranges::{AstNodeSourceRanges, SourceRange};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{
    SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_AstRawStringComparer,
    SourceTextModuleDescriptor_Entry, SourceTextModuleDescriptor_ModuleRequestComparer,
};
use crate::src::ast::scopes::Scope;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::hashing::{hash, hash_pair_i32_i8, hash_pair_isize_i8};
use crate::src::base::intrusive_set::IntrusiveSet;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::memcopy::{MemCopy, MemMove};
use crate::src::base::small_map::{
    SmallMap_4241, SmallMap_aef9, SmallMap_b8ea, SmallMap_c691, SmallMap_efe5, base_SmallMap_8e927, base_SmallMap_c3a61,
};
use crate::src::base::small_vector::{
    SmallVector_8e18, SmallVector_Block_ptr_4, SmallVector_LiftoffVarState_be21,
    SmallVector_OpIndex_16_ZoneAllocator_OpIndex, SmallVector_ShuffleWindow_8_c37c,
    SmallVector_bool_32_ZoneBoolAllocator, base_SmallVector_cb3a9, base_kInlineSize_b0ac7,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::label::Label;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::compiler::access_info::{ElementAccessInfo, PropertyAccessInfo};
use crate::src::compiler::backend::code_generator::CodeGenerator_EffectHandlerInfo;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, Instruction, InstructionOperand, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector::{
    InstructionSelector_CachedStateValues, InstructionSelector_FrameStateInput,
    InstructionSelector_FrameStateInput_Equal, InstructionSelector_FrameStateInput_Hash, PushParameter,
};
use crate::src::compiler::backend::jump_threading::{GapJumpRecord_Record, GapJumpRecord_RpoNumberHash};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    DelayedInsertionMapCompare, LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, LinearScanAllocator_UnhandledLiveRangeOrdering,
    LiveRange, RegisterAllocationData_PhiMapValue, TopLevelLiveRange, UsePosition,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, OperandAsKeyLess, PendingAssessment, RegisterAllocatorVerifier_DelayedAssessments,
};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry, LoopInfo};
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_Environment, BytecodeGraphBuilder_ExceptionHandler,
    BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
use crate::src::compiler::compilation_dependencies::{
    CompilationDependencies_CompilationDependencyEqual, CompilationDependencies_CompilationDependencyHash,
    CompilationDependency,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::control_path_state::ControlPathState;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::{EffectGraphReducer_NodeState, Variable, VariableTracker_State, VirtualObject};
use crate::src::compiler::escape_analysis_reducer::{NodeHashCache_NodeEquals, NodeHashCache_NodeHashCode};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Equal, FeedbackSource_Hash};
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTarget_Equal, PropertyAccessTarget_Hash};
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic_Candidate, JSInliningHeuristic_CandidateCompare};
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::loop_analysis::LoopTree_Loop;
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::{RepresentationSelector_NodeInfo, RepresentationSelector_NodeState};
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier_PerNodeData;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducer_06b8, EmitProjectionReducer_a479, EmitProjectionReducer_cfa1,
    EmitProjectionReducer_e842,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer_be4f;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer_813f;
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, BranchEliminationReducer_KnownCondition,
};
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor_BlockToClone;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::graph_builder::GraphBuilder_BlockData;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    TurboshaftSpecialRPONumberer_BlockData, TurboshaftSpecialRPONumberer_LoopInfo,
    TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducer_fa49;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationReducer_9dc1, LoadEliminationReplacement, MapMaskAndOr, MemoryAddress,
    turboshaft_LateLoadEliminationReducer_5058f,
};
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMap_Entry;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_finder::{LoopFinder_BlockCmp, LoopFinder_LoopInfo};
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer_e641;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_c5ed;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    IterationCount, LoopStackCheckElisionReducer, LoopUnrollingReducer_c2d0,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducer_4207, MachineOptimizationReducer_de0b,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, LoadOp, Operation, SaturatedUint8, Simd128ReplaceLaneOp, Simd128ShuffleOp, StoreOp, VariableData,
};
use crate::src::compiler::turboshaft::representations::MaybeRegisterRepresentation;
use crate::src::compiler::turboshaft::select_lowering_reducer::{SelectLoweringReducer, SelectLoweringReducer_4c77};
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, NoKeyData, SnapshotTableKey, SnapshotTableKey_0019, SnapshotTableKey_MapMaskAndOr_NoKeyData,
    SnapshotTableKey_ValueNode_ptr_NoKeyData, SnapshotTableKey_ValueType_NoKeyData, SnapshotTableKey_bool_NoKeyData,
    SnapshotTableKey_const_ValueNode_ptr_NoKeyData, SnapshotTable_MaybeSnapshot, SnapshotTable_Snapshot,
    SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_13633, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresKeyData, StoreObservability, StoreStoreEliminationReducer,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    StringEscapeAnalysisReducer_6c3f, StringEscapeAnalysisReducer_6c3f_Deduplicator,
    StringEscapeAnalysisReducer_6c3f_ElidedStringPart,
};
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer_5b99;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::use_map::UseMap_PerOperationUses;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_ed69;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_17bd_GetActiveLoopVariablesIndex, VariableReducer_2da5_GetActiveLoopVariablesIndex,
    VariableReducer_44b5_GetActiveLoopVariablesIndex, VariableReducer_60fb_GetActiveLoopVariablesIndex,
    VariableReducer_6376_GetActiveLoopVariablesIndex, VariableReducer_71aa_GetActiveLoopVariablesIndex,
    VariableReducer_GetActiveLoopVariablesIndex, VariableReducer_e806_GetActiveLoopVariablesIndex,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer_50fe;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    BaseData, OffsetListTraits, WasmLoadEliminationReducer, WasmMemoryAddress,
};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{
    PackNode, ShufflePackNode, StoreInfoCompare, StoreLoadInfo, WasmRevecReducer_77c2,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{
    DemandedByteAnalysis_DemandState, DemandedByteAnalysis_MultiUserBits, DemandedBytes,
    WasmShuffleAnalyzer_ShuffleWindow, WasmShuffleReducer_c6d1,
};
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::deoptimizer::frame_translation_builder::{
    FrameTranslationBuilder_Instruction, SignedOperand, SmallUnsignedOperand, UnsignedOperand,
};
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
use crate::src::handles::handles::{Handle, Handle_FixedUInt16Array, Handle_equal_to, Handle_hash};
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::{
    MaglevCallSiteInfo, MaglevGraphBuilder_HandlerTableEntry, MaglevGraphBuilder_MergeStatePtr,
    MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
};
use crate::src::maglev::maglev_ir::{
    DeoptFrame, Field, Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant,
    IntPtrConstant, LoadTaggedField, NodeBase, Phi, PropertyKey, RootConstant, SmiConstant, TaggedIndexConstant,
    TrustedConstant, Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ExitEdgeSplits;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckEliminationProcessor_BoundsCheckInfo;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_BlockPatch;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::module::{Module_Hash, Module_InState_SourceTextModule_5_6, internal_Module_InState_25c13};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::Representation;
use crate::src::objects::source_text_module::{SourceTextModule, SourceTextModule_AsyncEvaluationOrdinalCompare};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::parsing::parser::Parser_ExportClauseData;
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::regexp::experimental::experimental_compiler::FilterGroupsCompileVisitor_BFEntry;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, CharacterRange, Tree};
use crate::src::regexp::regexp_parser::ParserImpl_CaptureNameLess;
use crate::src::roots::roots::RootIndex;
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::turboshaft_graph_interface::{TurboshaftGraphBuildingInterface_BlockPhis, Value};
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_module::TypeDefinition;
use crate::src::wasm::wasm_module_builder::{
    WasmModuleBuilder_RecGroup, WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WasmElemSegment,
    WasmModuleBuilder_WasmElemSegment_Entry, WasmModuleBuilder_WasmElemSegment_Entry_Kind,
};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator, ZoneAllocator, ZoneAllocator_1b93, ZoneAllocator_2516, ZoneAllocator_3338,
    ZoneAllocator_3628, ZoneAllocator_3672, ZoneAllocator_40c4, ZoneAllocator_4cc7, ZoneAllocator_523c,
    ZoneAllocator_5449, ZoneAllocator_5e4d, ZoneAllocator_6244, ZoneAllocator_6e76, ZoneAllocator_7189,
    ZoneAllocator_93c7, ZoneAllocator_9cbb, ZoneAllocator_eebc, ZoneAllocator_f68d,
    ZoneAllocator_pair_const_AllocateOp_ptr_u32, ZoneAllocator_pair_const_AstRawString_ptr_i32,
    ZoneAllocator_pair_const_Block_ptr_BlockPhis, ZoneAllocator_pair_const_ObjectField_Key,
    ZoneAllocator_pair_const_OpIndex_BlockIndex, ZoneAllocator_pair_const_Phi_ptr_Phi_ptr,
    ZoneAllocator_pair_const_ValueNode_ptr_isize, ZoneAllocator_pair_const_u32_u32,
    internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9,
};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, flat_hash_map, flat_hash_map_229e, flat_hash_map_632d, flat_hash_map_8427,
    flat_hash_map_BasicBlock_ptr_3096, flat_hash_map_BasicBlock_ptr_7442, flat_hash_map_BasicBlock_ptr_bd10,
    flat_hash_map_BlockIndex_caf5, flat_hash_map_Block_ptr_98ca, flat_hash_map_DeoptFrame_ptr_79aa,
    flat_hash_map_MemoryAddress_764a, flat_hash_map_NodeBase_ptr_c67a, flat_hash_map_ObjectField_Key_4806,
    flat_hash_map_OpIndex_47ff, flat_hash_map_OpIndex_BaseData_bb73, flat_hash_map_OpIndex_a3fc,
    flat_hash_map_OpIndex_d12c, flat_hash_map_OpIndex_d45b, flat_hash_map_OpIndex_d7c2, flat_hash_map_OpIndex_e394,
    flat_hash_map_Phi_ptr_9637, flat_hash_map_Phi_ptr_Phi_ptr_3a72, flat_hash_map_V_String__0b86,
    flat_hash_map_ValueNode_ptr_06ad, flat_hash_map_ValueNode_ptr_797e, flat_hash_map_ValueNode_ptr_810b,
    flat_hash_map_b0d9, flat_hash_map_b442, flat_hash_map_c592, flat_hash_map_d656, flat_hash_map_dae9,
    flat_hash_map_i32_e38b, flat_hash_map_pair_OpIndex_i32_3535, flat_hash_map_u32_u32_Hash_u32_a691,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy, flat_hash_set, flat_hash_set_BasicBlock_ptr_bb95, flat_hash_set_DeoptFrame_ptr_3a4e,
    flat_hash_set_Phi_ptr_Hash_Eq_c5dd, flat_hash_set_V_None__bd4c, flat_hash_set_ValueNode_ptr_47b4,
    flat_hash_set_u32_Hash_u32_bae3,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_064a1;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_61e2b;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, Hash_pair_OpIndex_i32};
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducer_5904;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer_1d92, EmitProjectionReducer_31bb, EmitProjectionReducer_3397, EmitProjectionReducer_4497,
    EmitProjectionReducer_5868, EmitProjectionReducer_6235, EmitProjectionReducer_6aec, EmitProjectionReducer_89b7,
    EmitProjectionReducer_a2c5, EmitProjectionReducer_a72d, EmitProjectionReducer_c39a, EmitProjectionReducer_dbf2,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_2c3b_GetActiveLoopVariablesIndex;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23;

/// A drop-in replacement for std::vector that uses a Zone for its allocations,
/// and (contrary to a std::vector subclass with custom allocator) gives us
/// precise control over its implementation and performance characteristics.
///
/// When working on this code, keep the following rules of thumb in mind:
/// - Everything between {data_} and {end_} (exclusive) is a live instance of T.
///   When writing to these slots, use the {CopyingOverwrite} or
///   {MovingOverwrite} helpers.
/// - Everything between {end_} (inclusive) and {capacity_} (exclusive) is
///   considered uninitialized memory. When writing to these slots, use the
///   {CopyToNewStorage} or {MoveToNewStorage} helpers. Obviously, also use
///   these helpers to initialize slots in newly allocated backing stores.
/// - When shrinking, call ~T on all slots between the new and the old position
///   of {end_} to maintain the above invariant. Also call ~T on all slots in
///   discarded backing stores.
/// - The interface offered by {ZoneVector} should be a subset of
///   {std::vector}'s API, so that calling code doesn't need to be aware of
///   ZoneVector's implementation details and can assume standard C++ behavior.
///   (It's okay if we don't support everything that std::vector supports; we
///   can fill such gaps when use cases arise.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector<T> {
    pub zone_: *mut Zone,
    pub data_: *mut T,
    pub end_: *mut T,
    pub capacity_: *mut T,
}

pub type ZoneVector_array_Node_ptr_8 = ZoneVector<__Cr_array_b7f31<*mut Node, 8>>;

pub type ZoneVector_379b = ZoneVector<pair<*const AstRawString, *mut Expression>>;

pub type ZoneVector_pair_const_Block_ptr_usize = ZoneVector<pair<*const Block, usize>>;

pub type ZoneVector_37e7 = ZoneVector<pair<*const Operation, DemandedBytes>>;

pub type ZoneVector_pair_i32_i32 = ZoneVector<pair<i32, i32>>;

pub type ZoneVector_pair_i32_Node_ptr = ZoneVector<pair<i32, *mut crate::src::maglev::maglev_ir::Node>>;

pub type ZoneVector_pair_u32_ValueType = ZoneVector<pair<u32, ValueType>>;

pub type ZoneVector_011a = ZoneVector<pair<*mut ArrayLiteralBoilerplateBuilder, usize>>;

pub type ZoneVector_pair_Call_ptr_Scope_ptr = ZoneVector<pair<*mut Call, *mut Scope>>;

pub type ZoneVector_pair_ClassLiteral_ptr_usize = ZoneVector<pair<*mut ClassLiteral, usize>>;

pub type ZoneVector_pair_FunctionLiteral_ptr_usize = ZoneVector<pair<*mut FunctionLiteral, usize>>;

pub type ZoneVector_pair_GetTemplateObject_ptr_usize = ZoneVector<pair<*mut GetTemplateObject, usize>>;

pub type ZoneVector_b0f7 = ZoneVector<pair<*mut NativeFunctionLiteral, usize>>;

pub type ZoneVector_04d5 = ZoneVector<pair<*mut ObjectLiteralBoilerplateBuilder, usize>>;

pub type ZoneVector_8bb0 = ZoneVector<pair<*mut ProtoAssignmentSeqBuilder, usize>>;

pub type ZoneVector_pair_Tagged_Smi_u32 = ZoneVector<pair<Tagged_Smi, u32>>;

pub type ZoneVector_pair_BasicBlock_ptr_usize = ZoneVector<pair<*mut BasicBlock, usize>>;

pub type ZoneVector_pair_FieldAccess_Node_ptr = ZoneVector<pair<FieldAccess, *mut Node>>;

pub type ZoneVector_pair_Node_ptr_Representation = ZoneVector<pair<*mut Node, Representation>>;

pub type ZoneVector_pair_TopLevelLiveRange_ptr_i32 = ZoneVector<pair<*mut TopLevelLiveRange, i32>>;

pub type ZoneVector_pair_OpIndex_i32 = ZoneVector<pair<OpIndex, i32>>;

pub type ZoneVector_pair_OpIndex_InstructionOperand = ZoneVector<pair<OpIndex, InstructionOperand>>;

pub type ZoneVector_pair_OpIndex_OpIndex = ZoneVector<pair<OpIndex, OpIndex>>;

pub type ZoneVector_pair_Phi_ptr_Key = ZoneVector<pair<*mut Phi, Key>>;

pub type ZoneVector_pair_ModuleTypeIndex_u32 = ZoneVector<pair<ModuleTypeIndex, u32>>;

pub type ZoneVector_Tagged_SourceTextModule = ZoneVector<internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>>;

pub type ZoneVector_e0e6 = ZoneVector<ControlPathState<BranchCondition, 0>>;

pub type ZoneVector_ControlPathState_NodeWithType_1 = ZoneVector<ControlPathState<NodeWithType, 1>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_0a150 =
    ZoneVector<GraphVisitor_BlockToClone<BranchEliminationReducer<EmitProjectionReducer_a72d>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_8076e =
    ZoneVector<GraphVisitor_BlockToClone<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_5536e =
    ZoneVector<GraphVisitor_BlockToClone<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_a111a =
    ZoneVector<GraphVisitor_BlockToClone<EmitProjectionReducer<ValueNumberingReducer_c194>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_1422c =
    ZoneVector<GraphVisitor_BlockToClone<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_58dc4 =
    ZoneVector<GraphVisitor_BlockToClone<turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_e074e =
    ZoneVector<GraphVisitor_BlockToClone<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>>;

pub type internal_ZoneVector_BlockToClone_b85d2 =
    ZoneVector<GraphVisitor_BlockToClone<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>>;

pub type internal_ZoneVector_BlockToClone_27bf8 =
    ZoneVector<GraphVisitor_BlockToClone<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_42353 =
    ZoneVector<GraphVisitor_BlockToClone<MachineLoweringReducer<EmitProjectionReducer_4497>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_f5f61 =
    ZoneVector<GraphVisitor_BlockToClone<MachineOptimizationReducer<EmitProjectionReducer_c39a>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_f1411 =
    ZoneVector<GraphVisitor_BlockToClone<SelectLoweringReducer<EmitProjectionReducer_31bb>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_1f963 =
    ZoneVector<GraphVisitor_BlockToClone<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_BlockToClone_0b1d1 =
    ZoneVector<GraphVisitor_BlockToClone<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>>;

pub type internal_ZoneVector_BlockToClone_a2cc6 =
    ZoneVector<GraphVisitor_BlockToClone<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>>;

pub type internal_ZoneVector_BlockToClone_0ade8 =
    ZoneVector<GraphVisitor_BlockToClone<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>>;

#[cfg(feature = "unittests")]
pub type ZoneVector_Entry_ptr =
    ZoneVector<*mut LayeredHashMap_Entry<BranchEliminationReducer_KnownCondition<EmitProjectionReducer_a72d>>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_SnapshotData_ptr_23e63 = ZoneVector<
    *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

pub type internal_ZoneVector_Snapshot_1d13f = ZoneVector<SnapshotTable_Snapshot<bool, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_e5b56 = ZoneVector<*mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_ZoneVector_MaybeSnapshot_60161 = ZoneVector<SnapshotTable_MaybeSnapshot<*const ValueNode, NoKeyData>>;

pub type internal_ZoneVector_Snapshot_a3397 = ZoneVector<SnapshotTable_Snapshot<*const ValueNode, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_a275e =
    ZoneVector<*mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneVector_SnapshotData_ptr_545ac =
    ZoneVector<*mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type internal_ZoneVector_SnapshotData_ptr_7f860 = ZoneVector<*mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_ZoneVector_Snapshot_e0308 = ZoneVector<SnapshotTable_Snapshot<MapMaskAndOr, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_64c37 =
    ZoneVector<*mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_ZoneVector_Snapshot_c8fb9 = ZoneVector<SnapshotTable_Snapshot<OpIndex, KeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_4be35 = ZoneVector<*mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_ZoneVector_Snapshot_9a288 = ZoneVector<SnapshotTable_Snapshot<OpIndex, VariableData>>;

pub type internal_ZoneVector_SnapshotData_ptr_37c1f =
    ZoneVector<*mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_ZoneVector_Snapshot_67270 = ZoneVector<
    SnapshotTable_Snapshot<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_ZoneVector_SnapshotData_ptr_ec6e5 = ZoneVector<
    *mut SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_ZoneVector_Snapshot_5999f =
    ZoneVector<SnapshotTable_Snapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_43f88 =
    ZoneVector<*mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_ZoneVector_Snapshot_59d5b = ZoneVector<SnapshotTable_Snapshot<Type, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_9144b = ZoneVector<*mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_ZoneVector_Snapshot_cde86 = ZoneVector<SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_bbcaf =
    ZoneVector<*mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_1bd21 =
    ZoneVector<*mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_ZoneVector_MaybeSnapshot_7831c = ZoneVector<SnapshotTable_MaybeSnapshot<ValueType, NoKeyData>>;

pub type internal_ZoneVector_SnapshotData_ptr_de3f9 = ZoneVector<*mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneVector_2cf1 = ZoneVector<
    *mut turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type ZoneVector_SnapshotTableEntry_i32_Data_ptr =
    ZoneVector<*mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type ZoneVector_8677 = ZoneVector<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type ZoneVector_2125 = ZoneVector<*mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type ZoneVector_ae0c = ZoneVector<
    *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type ZoneVector_d6ac =
    ZoneVector<*mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneVector_5c76 = ZoneVector<*mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

pub type ZoneVector_Variable =
    ZoneVector<SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>>;

impl rt::Destroy for ZoneVector<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>) {
        ZoneVector::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>::internal_dtor_29d40(this)
    }
}

impl<T: Copy> ZoneVector<T> {
    /// Constructs an empty vector.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<T>(),
            end_: std::ptr::null_mut::<T>(),
            capacity_: std::ptr::null_mut::<T>(),
        }
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// constructed via the default constructor.
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_0b163(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<T>(zone, size) } else { std::ptr::null_mut::<T>() },
            end_: std::ptr::null_mut::<T>(),
            capacity_: std::ptr::null_mut::<T>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, rt::zeroed::<T>());
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// having the value {def}.
    #[inline]
    pub unsafe fn new_usize_T_Zone_ptr(size: usize, def: T, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<T>(zone, size) } else { std::ptr::null_mut::<T>() },
            end_: std::ptr::null_mut::<T>(),
            capacity_: std::ptr::null_mut::<T>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with the contents of the given
    /// initializer list.
    #[inline]
    pub unsafe fn new_T_Zone_ptr(list: initializer_list<T>, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<T>(),
            end_: std::ptr::null_mut::<T>(),
            capacity_: std::ptr::null_mut::<T>(),
        };
        let size = list.size();
        if size > 0 {
            this.data_ = Zone::AllocateArray::<T>(zone, size);
            Self::internal_CopyToNewStorage_T_T_T_7299d(&raw mut this, this.data_, list.begin(), list.end());
        } else {
            this.data_ = std::ptr::null_mut::<T>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }

    /// Constructs a new vector and fills it with the contents of the range
    /// [first, last).
    #[inline]
    pub unsafe fn internal_new_T_T_Zone_ptr_102_9f7c7(mut first: *const T, last: *const T, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<T>(),
            end_: std::ptr::null_mut::<T>(),
            capacity_: std::ptr::null_mut::<T>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data_ = if size > 0 { Zone::AllocateArray::<T>(zone, size) } else { std::ptr::null_mut::<T>() };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_T_c54d3(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<T>();
        (*this).end_ = std::ptr::null_mut::<T>();
        (*this).capacity_ = std::ptr::null_mut::<T>();
        Self::internal_op_assign_T_fa537(this, other);
    }

    #[inline]
    pub unsafe fn internal_ctor_T_526a1(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<T>();
        (*this).end_ = std::ptr::null_mut::<T>();
        (*this).capacity_ = std::ptr::null_mut::<T>();
        Self::internal_op_assign_T_d2e55(this, other);
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn internal_op_assign_T_fa537(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let dst = (*this).data_;
            let size = Self::size(other);
            if size != 0 {
                MemCopy(dst as *mut rt::c_void, src as *const rt::c_void, size.wrapping_mul(size_of::<T>()));
            }
            (*this).end_ = dst.add(size);
        } else {
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray::<T>((*this).zone_, new_cap);
                Self::internal_CopyToNewStorage_T_T_T_7299d(this, (*this).data_, (*other).data_, (*other).end_);
            } else {
                (*this).data_ = std::ptr::null_mut::<T>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_d2e55(this: *mut Self, other: *mut Self) -> *mut Self {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<T>();
        (*other).end_ = std::ptr::null_mut::<T>();
        (*other).data_ = (*other).end_;
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const T) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data_.add(new_size);
            let assignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::internal_CopyingOverwrite_T_T_aec55(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage(this, p, value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::internal_clear_b4641(this);
            Self::internal_EnsureCapacity_usize_0c955(this, new_size);
            let new_end = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_T_T_594_72c1d(this, p, *value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }

    #[inline]
    pub unsafe fn internal_reserve_usize_5e1d3(this: *mut Self, new_cap: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_cap);
    }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const T { (*this).data_ }

    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut T { (*this).data_.add(pos) }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut T { Self::at(this, pos) }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).data_ }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const T { (*this).data_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).data_ }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).data_ }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> *const T { (*this).data_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).end_ }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).end_ }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> *const T { (*this).end_ }

    #[inline]
    pub unsafe fn internal_push_back_T_8c5cf(this: *mut Self, value: *const T) {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let v_1 = (*this).end_;
        (*this).end_ = v_1.add(1);
        Self::internal_emplace_at_T_T_594_72c1d(this, v_1, *value);
    }

    #[inline]
    pub unsafe fn internal_push_back_T_ed28d(this: *mut Self, value: *mut T) {
        Self::internal_emplace_back_T_323_2f45f(this, value);
    }

    #[inline]
    pub unsafe fn internal_push_back_T_687cb(this: *mut Self, value: *mut T) {
        Self::internal_emplace_back_T_323_5030d(this, value);
    }

    #[inline]
    pub unsafe fn internal_emplace_back_T_323_2f45f(this: *mut Self, args: *mut T) -> *mut T {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn internal_emplace_back_T_323_5030d(this: *mut Self, args: *mut T) -> *mut T {
        Self::internal_EnsureOneMoreCapacity_fba5d(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn internal_insert_T_T_T_332_303ed(
        this: *mut Self,
        pos: *const T,
        first: *const T,
        last: *const T,
    ) -> *mut T {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        MemCopy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<T>()));
        position
    }

    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_82ce5(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_46537(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_fba5d(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_1ddb7(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_0c955(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_46537(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage(this: *mut Self, dst: *mut T, src: *const T) {
        Self::internal_emplace_at_T_T_594_72c1d(this, dst, *src);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_T_T_107b9(this: *mut Self, dst: *mut T, src: *mut T) {
        Self::internal_emplace_at_T_T_594_72c1d(this, dst, *src);
    }

    #[inline(always)]
    pub unsafe fn internal_CopyToNewStorage_T_T_T_7299d(
        this: *mut Self,
        dst: *mut T,
        src: *const T,
        src_end: *const T,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_T_T_T_f9587(this: *mut Self, dst: *mut T, src: *mut T, src_end: *const T) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_T_T_T_115bb(
        this: *mut Self,
        mut dst: *mut T,
        mut src: *mut T,
        src_end: *const T,
    ) {
        while (src as *const T) < src_end {
            Self::internal_MoveToNewStorage_T_T_107b9(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_46537(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<T>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::internal_MoveToNewStorage_T_T_T_f9587(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_1ddb7(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<T>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::internal_MoveToNewStorage_T_T_T_115bb(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_T_T_594_72c1d(this: *mut Self, target: *mut T, value: T) {
        rt::new_at(target, value);
    }
}

impl ZoneVector<bool> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_4a3b9(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<bool>(zone, size) } else { std::ptr::null_mut::<bool>() },
            end_: std::ptr::null_mut::<bool>(),
            capacity_: std::ptr::null_mut::<bool>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, false);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<*const CFunctionInfo> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_e5e2b(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<*const CFunctionInfo>(zone, size)
            } else {
                std::ptr::null_mut::<*const CFunctionInfo>()
            },
            end_: std::ptr::null_mut::<*const CFunctionInfo>(),
            capacity_: std::ptr::null_mut::<*const CFunctionInfo>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, std::ptr::null::<CFunctionInfo>());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<i32> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_a5152(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<i32>(zone, size) } else { std::ptr::null_mut::<i32>() },
            end_: std::ptr::null_mut::<i32>(),
            capacity_: std::ptr::null_mut::<i32>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_1c5bd(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, 0);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn crbegin(this: *const Self) -> reverse_iterator<*const i32> {
        make_reverse_iterator::<*const i32>(Self::cend(this))
    }

    #[inline]
    pub unsafe fn crend(this: *const Self) -> reverse_iterator<*const i32> {
        make_reverse_iterator::<*const i32>(Self::cbegin(this))
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref(this: *mut Self, args: *const i32) -> *mut i32 {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl<T: Copy> ZoneVector<__Cr_optional_15d95<T>> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_6e65f(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<__Cr_optional_15d95<T>>(zone, size)
            } else {
                std::ptr::null_mut::<__Cr_optional_15d95<T>>()
            },
            end_: std::ptr::null_mut::<__Cr_optional_15d95<T>>(),
            capacity_: std::ptr::null_mut::<__Cr_optional_15d95<T>>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, __Cr_optional_15d95::<T>::__Cr_new_0c043());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_2c14d(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, __Cr_optional_15d95::<T>::__Cr_new_0c043());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl<T: Copy> ZoneVector<pair<*mut T, usize>> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_20dcb(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<pair<*mut T, usize>>(zone, size)
            } else {
                std::ptr::null_mut::<pair<*mut T, usize>>()
            },
            end_: std::ptr::null_mut::<pair<*mut T, usize>>(),
            capacity_: std::ptr::null_mut::<pair<*mut T, usize>>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, pair::<*mut T, usize>::__Cr_new_134_ef227());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector_pair_Call_ptr_Scope_ptr {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_95fd7(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<pair<*mut Call, *mut Scope>>(zone, size)
            } else {
                std::ptr::null_mut::<pair<*mut Call, *mut Scope>>()
            },
            end_: std::ptr::null_mut::<pair<*mut Call, *mut Scope>>(),
            capacity_: std::ptr::null_mut::<pair<*mut Call, *mut Scope>>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, pair::<*mut Call, *mut Scope>::new_608c());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<u8> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_4a40c(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<u8>(zone, size) } else { std::ptr::null_mut::<u8>() },
            end_: std::ptr::null_mut::<u8>(),
            capacity_: std::ptr::null_mut::<u8>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_c794b(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, 0);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<u32> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_bf0ce(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<u32>(zone, size) } else { std::ptr::null_mut::<u32>() },
            end_: std::ptr::null_mut::<u32>(),
            capacity_: std::ptr::null_mut::<u32>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_72cc5(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<usize>(zone, size) } else { std::ptr::null_mut::<usize>() },
            end_: std::ptr::null_mut::<usize>(),
            capacity_: std::ptr::null_mut::<usize>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<Handle<Object>> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_70770(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<Handle<Object>>(zone, size)
            } else {
                std::ptr::null_mut::<Handle<Object>>()
            },
            end_: std::ptr::null_mut::<Handle<Object>>(),
            capacity_: std::ptr::null_mut::<Handle<Object>>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, Handle::<Object>::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_f005b(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, Handle::<Object>::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl<T: Copy> ZoneVector<*mut T> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_b8ab7(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<*mut T>(zone, size) } else { std::ptr::null_mut::<*mut T>() },
            end_: std::ptr::null_mut::<*mut T>(),
            capacity_: std::ptr::null_mut::<*mut T>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, std::ptr::null_mut::<T>());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_c82b9(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, std::ptr::null_mut::<T>());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<*const *mut T> {
        make_reverse_iterator::<*const *mut T>(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn rend_const(this: *const Self) -> reverse_iterator<*const *mut T> {
        make_reverse_iterator::<*const *mut T>(Self::begin_const(this))
    }
}

impl ZoneVector<MachineType> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_a01d3(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<MachineType>(zone, size)
            } else {
                std::ptr::null_mut::<MachineType>()
            },
            end_: std::ptr::null_mut::<MachineType>(),
            capacity_: std::ptr::null_mut::<MachineType>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, MachineType::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<SourceRange> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_441d4(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<SourceRange>(zone, size)
            } else {
                std::ptr::null_mut::<SourceRange>()
            },
            end_: std::ptr::null_mut::<SourceRange>(),
            capacity_: std::ptr::null_mut::<SourceRange>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, SourceRange::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<RepresentationSelector_NodeInfo> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_1d9a0(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<RepresentationSelector_NodeInfo>(zone, size)
            } else {
                std::ptr::null_mut::<RepresentationSelector_NodeInfo>()
            },
            end_: std::ptr::null_mut::<RepresentationSelector_NodeInfo>(),
            capacity_: std::ptr::null_mut::<RepresentationSelector_NodeInfo>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, RepresentationSelector_NodeInfo::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_a0f8d(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, RepresentationSelector_NodeInfo::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<RpoNumber> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_39ddf(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<RpoNumber>(zone, size)
            } else {
                std::ptr::null_mut::<RpoNumber>()
            },
            end_: std::ptr::null_mut::<RpoNumber>(),
            capacity_: std::ptr::null_mut::<RpoNumber>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, RpoNumber::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<GraphBuilder_BlockData> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_112be(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<GraphBuilder_BlockData>(zone, size)
            } else {
                std::ptr::null_mut::<GraphBuilder_BlockData>()
            },
            end_: std::ptr::null_mut::<GraphBuilder_BlockData>(),
            capacity_: std::ptr::null_mut::<GraphBuilder_BlockData>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, GraphBuilder_BlockData::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<LoadEliminationReplacement> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_ff422(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<LoadEliminationReplacement>(zone, size)
            } else {
                std::ptr::null_mut::<LoadEliminationReplacement>()
            },
            end_: std::ptr::null_mut::<LoadEliminationReplacement>(),
            capacity_: std::ptr::null_mut::<LoadEliminationReplacement>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, LoadEliminationReplacement::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<OpIndex> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_6d6f8(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 { Zone::AllocateArray::<OpIndex>(zone, size) } else { std::ptr::null_mut::<OpIndex>() },
            end_: std::ptr::null_mut::<OpIndex>(),
            capacity_: std::ptr::null_mut::<OpIndex>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, OpIndex::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_cbf54(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, OpIndex::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<SaturatedUint8> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_ba60f(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<SaturatedUint8>(zone, size)
            } else {
                std::ptr::null_mut::<SaturatedUint8>()
            },
            end_: std::ptr::null_mut::<SaturatedUint8>(),
            capacity_: std::ptr::null_mut::<SaturatedUint8>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, SaturatedUint8::new());
            p = p.add(1);
        }
        this
    }
}

impl internal_ZoneVector_MaybeSnapshot_7831c {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_2ebf7(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<SnapshotTable_MaybeSnapshot<ValueType, NoKeyData>>(zone, size)
            } else {
                std::ptr::null_mut::<SnapshotTable_MaybeSnapshot<ValueType, NoKeyData>>()
            },
            end_: std::ptr::null_mut::<SnapshotTable_MaybeSnapshot<ValueType, NoKeyData>>(),
            capacity_: std::ptr::null_mut::<SnapshotTable_MaybeSnapshot<ValueType, NoKeyData>>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(
                &raw mut this,
                p,
                SnapshotTable_MaybeSnapshot::<ValueType, NoKeyData>::new(),
            );
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<TurboshaftSpecialRPONumberer_BlockData> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_7dc34(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<TurboshaftSpecialRPONumberer_BlockData>(zone, size)
            } else {
                std::ptr::null_mut::<TurboshaftSpecialRPONumberer_BlockData>()
            },
            end_: std::ptr::null_mut::<TurboshaftSpecialRPONumberer_BlockData>(),
            capacity_: std::ptr::null_mut::<TurboshaftSpecialRPONumberer_BlockData>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, TurboshaftSpecialRPONumberer_BlockData::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<UseMap_PerOperationUses> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_b9530(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<UseMap_PerOperationUses>(zone, size)
            } else {
                std::ptr::null_mut::<UseMap_PerOperationUses>()
            },
            end_: std::ptr::null_mut::<UseMap_PerOperationUses>(),
            capacity_: std::ptr::null_mut::<UseMap_PerOperationUses>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, UseMap_PerOperationUses::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<MaglevGraphBuilder_MergeStatePtr> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_70497(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<MaglevGraphBuilder_MergeStatePtr>(zone, size)
            } else {
                std::ptr::null_mut::<MaglevGraphBuilder_MergeStatePtr>()
            },
            end_: std::ptr::null_mut::<MaglevGraphBuilder_MergeStatePtr>(),
            capacity_: std::ptr::null_mut::<MaglevGraphBuilder_MergeStatePtr>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, MaglevGraphBuilder_MergeStatePtr::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2995b(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MaglevGraphBuilder_MergeStatePtr::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }
}

impl ZoneVector<MaglevLoopPeeler_ExitEdgeSplits> {
    #[inline]
    pub unsafe fn internal_new_usize_Zone_ptr_f1b4c(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<MaglevLoopPeeler_ExitEdgeSplits>(zone, size)
            } else {
                std::ptr::null_mut::<MaglevLoopPeeler_ExitEdgeSplits>()
            },
            end_: std::ptr::null_mut::<MaglevLoopPeeler_ExitEdgeSplits>(),
            capacity_: std::ptr::null_mut::<MaglevLoopPeeler_ExitEdgeSplits>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, MaglevLoopPeeler_ExitEdgeSplits::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<ZoneVector<*mut LiveRange>> {
    #[inline]
    pub unsafe fn new_usize_ZoneVector_LiveRange_ptr_Zone_ptr(
        size: usize,
        def: *mut ZoneVector<*mut LiveRange>,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray::<ZoneVector<*mut LiveRange>>(zone, size)
            } else {
                std::ptr::null_mut::<ZoneVector<*mut LiveRange>>()
            },
            end_: std::ptr::null_mut::<ZoneVector<*mut LiveRange>>(),
            capacity_: std::ptr::null_mut::<ZoneVector<*mut LiveRange>>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_463db(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }
}

impl<A0: Copy> ZoneVector<A0> {
    #[inline]
    pub unsafe fn internal_new_T_T_Zone_ptr_102_7ae15(mut first: *mut A0, last: *mut A0, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<A0>(),
            end_: std::ptr::null_mut::<A0>(),
            capacity_: std::ptr::null_mut::<A0>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data_ = if size > 0 { Zone::AllocateArray::<A0>(zone, size) } else { std::ptr::null_mut::<A0>() };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn internal_resize_usize_135c5(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, rt::zeroed::<A0>());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn resize_T(this: *mut Self, new_size: usize, value: *const A0) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, *value);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn internal_clear_b4641(this: *mut Self) { (*this).end_ = (*this).data_; }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut A0 { (*this).data_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn at_const(this: *const Self, pos: usize) -> *const A0 { (*this).data_.add(pos) }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, pos: usize) -> *const A0 { Self::at_const(this, pos) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut A0 { (*this).end_.sub(1) }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const A0 { (*this).end_.sub(1) }

    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut A0> {
        make_reverse_iterator::<*mut A0>(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut A0> {
        make_reverse_iterator::<*mut A0>(Self::begin(this))
    }

    #[inline]
    pub unsafe fn internal_pop_back_25ff7(this: *mut Self) { (*this).end_ = (*this).end_.sub(1); }

    #[inline]
    pub unsafe fn internal_insert_T_T_T_332_debc1(
        this: *mut Self,
        pos: *const A0,
        first: *mut A0,
        last: *mut A0,
    ) -> *mut A0 {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        MemCopy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<A0>()));
        position
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const A0, count: usize, value: *const A0) -> *mut A0 {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            Self::internal_CopyingOverwrite_T_T_aec55(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_T_T_594_72c1d(this, dst, *value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const A0) -> *mut A0 {
        if pos == Self::end(this) as *const A0 {
            return pos as *mut A0;
        }
        Self::erase_usize(this, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_T(this: *mut Self, first: *const A0, last: *const A0) -> *mut A0 {
        if first == last {
            return first as *mut A0;
        }
        Self::erase_usize(this, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn internal_CopyingOverwrite_T_T_aec55(this: *mut Self, dst: *mut A0, src: *const A0) { *dst = *src; }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_T(this: *mut Self, dst: *mut A0, src: *mut A0, src_end: *const A0) {
        MemMove(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<A0>()),
        );
    }

    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const A0,
        count: usize,
        assignable: *mut usize,
    ) -> *mut A0 {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray::<A0>((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::internal_MoveToNewStorage_T_T_T_f9587(this, (*this).data_, old_data, pos);
                Self::internal_MoveToNewStorage_T_T_T_f9587(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut A0,
                    old_end,
                );
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots = to_shift.min(count);
            *assignable = assignable_slots;
            if to_shift > 0 {
                // Add V8_ASSUME to silence gcc null check warning.
                rt::memmove(
                    pos.add(count) as *mut rt::c_void,
                    pos as *const rt::c_void,
                    to_shift.wrapping_mul(size_of::<A0>()),
                );
            }
            (*this).end_ = (*this).end_.add(count);
            return (*this).data_.add(index);
        }
        (*this).data_.add(index)
    }

    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, first: *const A0, count: usize) -> *mut A0 {
        let position = first as *mut A0;
        Self::MovingOverwrite_T(this, position, position.add(count), Self::end(this));
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        position
    }
}

impl ZoneVector<pair_Variable_OpIndex> {
    #[inline]
    pub unsafe fn ctor_ZoneVector_pair_Variable_OpIndex_ref(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<pair_Variable_OpIndex>();
        (*this).end_ = std::ptr::null_mut::<pair_Variable_OpIndex>();
        (*this).capacity_ = std::ptr::null_mut::<pair_Variable_OpIndex>();
        Self::op_assign_ZoneVector_pair_Variable_OpIndex_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_ZoneVector_pair_Variable_OpIndex_ref(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            while dst < (*this).end_ && src < (*other).end_ {
                let a_1 = src as *const pair_Variable_OpIndex;
                pair_Variable_OpIndex::__Cr_op_assign_T_137b1(dst, a_1);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_T_T_594_72c1d(this, dst, *src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray::<pair_Variable_OpIndex>((*this).zone_, new_cap);
                Self::internal_CopyToNewStorage_T_T_T_5ef1f(this, (*this).data_, (*other).data_, (*other).end_);
            } else {
                (*this).data_ = std::ptr::null_mut::<pair_Variable_OpIndex>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector<ZoneVector<MapRef>> {
    #[inline]
    pub unsafe fn ctor_ZoneVector_ZoneVector_MapRef_ref(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<ZoneVector<MapRef>>();
        (*this).end_ = std::ptr::null_mut::<ZoneVector<MapRef>>();
        (*this).capacity_ = std::ptr::null_mut::<ZoneVector<MapRef>>();
        Self::op_assign_ZoneVector_ZoneVector_MapRef_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_ZoneVector_ZoneVector_MapRef_ref(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            while dst < (*this).end_ && src < (*other).end_ {
                let a_1 = src as *const ZoneVector<MapRef>;
                ZoneVector::<MapRef>::internal_op_assign_T_fa537(dst, a_1);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_T_T_594_463db(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray::<ZoneVector<MapRef>>((*this).zone_, new_cap);
                Self::CopyToNewStorage_ZoneVector_MapRef_ptr_ZoneVector_MapRef_ptr_Zon(
                    this,
                    (*this).data_,
                    (*other).data_,
                    (*other).end_,
                );
            } else {
                (*this).data_ = std::ptr::null_mut::<ZoneVector<MapRef>>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn push_back_ZoneVector_MapRef_ref(this: *mut Self, value: *mut ZoneVector<MapRef>) {
        Self::emplace_back_ZoneVector_MapRef(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back_ZoneVector_MapRef(
        this: *mut Self,
        args: *mut ZoneVector<MapRef>,
    ) -> *mut ZoneVector<MapRef> {
        Self::internal_EnsureOneMoreCapacity_56755(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        ZoneVector::<MapRef>::internal_ctor_T_526a1(ptr, args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_ZoneVector_MapRef_ptr_ZoneVector_MapRef_ptr(
        this: *mut Self,
        dst: *mut ZoneVector<MapRef>,
        src: *const ZoneVector<MapRef>,
    ) {
        Self::internal_emplace_at_T_T_594_463db(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_ZoneVector_MapRef_ptr_ZoneVector_MapRef_ptr_Zon(
        this: *mut Self,
        mut dst: *mut ZoneVector<MapRef>,
        mut src: *const ZoneVector<MapRef>,
        src_end: *const ZoneVector<MapRef>,
    ) {
        while src < src_end {
            Self::CopyToNewStorage_ZoneVector_MapRef_ptr_ZoneVector_MapRef_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector<PropertyAccessInfo> {
    #[inline]
    pub unsafe fn ctor_ZoneVector_PropertyAccessInfo_ref(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<PropertyAccessInfo>();
        (*this).end_ = std::ptr::null_mut::<PropertyAccessInfo>();
        (*this).capacity_ = std::ptr::null_mut::<PropertyAccessInfo>();
        Self::op_assign_ZoneVector_PropertyAccessInfo_ref(this, other);
    }

    #[inline]
    pub unsafe fn op_assign_ZoneVector_PropertyAccessInfo_ref(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            while dst < (*this).end_ && src < (*other).end_ {
                let a_1 = src as *const PropertyAccessInfo;
                PropertyAccessInfo::op_assign(dst, a_1);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_PropertyAccessInfo_ptr_PropertyAccessInfo_ref_5_d812d(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray::<PropertyAccessInfo>((*this).zone_, new_cap);
                Self::CopyToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr_P(
                    this,
                    (*this).data_,
                    (*other).data_,
                    (*other).end_,
                );
            } else {
                (*this).data_ = std::ptr::null_mut::<PropertyAccessInfo>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn internal_push_back_PropertyAccessInfo_ref_4b8a3(this: *mut Self, value: *const PropertyAccessInfo) {
        Self::internal_EnsureOneMoreCapacity_300eb(this);
        let v_1 = (*this).end_;
        (*this).end_ = v_1.add(1);
        Self::internal_emplace_at_PropertyAccessInfo_ptr_PropertyAccessInfo_ref_5_d812d(this, v_1, value);
    }

    #[inline]
    pub unsafe fn internal_push_back_PropertyAccessInfo_ref_1bdfe(this: *mut Self, value: *mut PropertyAccessInfo) {
        Self::emplace_back_PropertyAccessInfo(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back_PropertyAccessInfo(
        this: *mut Self,
        args: *mut PropertyAccessInfo,
    ) -> *mut PropertyAccessInfo {
        Self::internal_EnsureOneMoreCapacity_300eb(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_8bb63(ptr, args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_300eb(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_590a9(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr(
        this: *mut Self,
        dst: *mut PropertyAccessInfo,
        src: *const PropertyAccessInfo,
    ) {
        Self::internal_emplace_at_PropertyAccessInfo_ptr_PropertyAccessInfo_ref_5_d812d(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr(
        this: *mut Self,
        dst: *mut PropertyAccessInfo,
        src: *mut PropertyAccessInfo,
    ) {
        Self::internal_emplace_at_PropertyAccessInfo_ptr_PropertyAccessInfo_ref_5_1e6ee(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr_P(
        this: *mut Self,
        mut dst: *mut PropertyAccessInfo,
        mut src: *const PropertyAccessInfo,
        src_end: *const PropertyAccessInfo,
    ) {
        while src < src_end {
            Self::CopyToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr_P(
        this: *mut Self,
        mut dst: *mut PropertyAccessInfo,
        mut src: *mut PropertyAccessInfo,
        src_end: *const PropertyAccessInfo,
    ) {
        while (src as *const PropertyAccessInfo) < src_end {
            Self::MoveToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_590a9(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<PropertyAccessInfo>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_PropertyAccessInfo_ptr_PropertyAccessInfo_ptr_P(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_PropertyAccessInfo_ptr_PropertyAccessInfo_ref_5_d812d(
        this: *mut Self,
        target: *mut PropertyAccessInfo,
        p1: *const PropertyAccessInfo,
    ) {
        PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_68478(target, p1);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_PropertyAccessInfo_ptr_PropertyAccessInfo_ref_5_1e6ee(
        this: *mut Self,
        target: *mut PropertyAccessInfo,
        p1: *mut PropertyAccessInfo,
    ) {
        PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_8bb63(target, p1);
    }
}

impl ZoneVector<TurboshaftSpecialRPONumberer_LoopInfo> {
    #[inline]
    pub unsafe fn internal_dtor_fd070(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            TurboshaftSpecialRPONumberer_LoopInfo::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }

    #[inline]
    pub unsafe fn resize_LoopInfo_ref(
        this: *mut Self,
        new_size: usize,
        value: *const TurboshaftSpecialRPONumberer_LoopInfo,
    ) {
        Self::internal_EnsureCapacity_usize_eead0(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_LoopInfo_ptr_LoopInfo_ref_594_7559e(this, p, value);
            p = p.add(1);
        }
        let mut p = new_end;
        while p < (*this).end_ {
            TurboshaftSpecialRPONumberer_LoopInfo::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_eead0(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_a5a5a(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_f83b0(
        this: *mut Self,
        dst: *mut TurboshaftSpecialRPONumberer_LoopInfo,
        src: *mut TurboshaftSpecialRPONumberer_LoopInfo,
    ) {
        Self::internal_emplace_at_LoopInfo_ptr_LoopInfo_ref_594_0d78b(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_LoopInfo_ptr_f1d5b(
        this: *mut Self,
        mut dst: *mut TurboshaftSpecialRPONumberer_LoopInfo,
        mut src: *mut TurboshaftSpecialRPONumberer_LoopInfo,
        src_end: *const TurboshaftSpecialRPONumberer_LoopInfo,
    ) {
        while (src as *const TurboshaftSpecialRPONumberer_LoopInfo) < src_end {
            Self::internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_f83b0(this, dst, src);
            TurboshaftSpecialRPONumberer_LoopInfo::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_a5a5a(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<TurboshaftSpecialRPONumberer_LoopInfo>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_LoopInfo_ptr_f1d5b(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_LoopInfo_ptr_LoopInfo_ref_594_7559e(
        this: *mut Self,
        target: *mut TurboshaftSpecialRPONumberer_LoopInfo,
        p1: *const TurboshaftSpecialRPONumberer_LoopInfo,
    ) {
        TurboshaftSpecialRPONumberer_LoopInfo::turboshaft_ctor_LoopInfo_ref_8a743(target, p1);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_LoopInfo_ptr_LoopInfo_ref_594_0d78b(
        this: *mut Self,
        target: *mut TurboshaftSpecialRPONumberer_LoopInfo,
        p1: *mut TurboshaftSpecialRPONumberer_LoopInfo,
    ) {
        TurboshaftSpecialRPONumberer_LoopInfo::turboshaft_ctor_LoopInfo_ref_98742(target, p1);
    }
}

impl ZoneVector<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame> {
    #[inline]
    pub unsafe fn internal_dtor_29d40(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            TurboshaftSpecialRPONumberer_SpecialRPOStackFrame::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }

    #[inline]
    pub unsafe fn internal_reserve_usize_e909e(this: *mut Self, new_cap: usize) {
        Self::internal_EnsureCapacity_usize_81714(this, new_cap);
    }

    #[inline]
    pub unsafe fn internal_pop_back_aa185(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        TurboshaftSpecialRPONumberer_SpecialRPOStackFrame::dtor((*this).end_);
    }

    #[inline]
    pub unsafe fn emplace_back_Block_ptr_ref_41c2(
        this: *mut Self,
        args: *mut *const Block,
        args_2: *mut i32,
        args_3: *mut SmallVector_Block_ptr_4,
    ) -> *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame {
        Self::internal_EnsureOneMoreCapacity_9271b(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        {
            rt::temp!(t_3, SmallVector_Block_ptr_4);
            TurboshaftSpecialRPONumberer_SpecialRPOStackFrame::ctor_Block_ptr(ptr, *args, *args_2 as usize, {
                SmallVector_Block_ptr_4::base_ctor_T_d3893::<{ base_kInlineSize_b0ac7 }>(t_3.p(), args_3);
                t_3.live()
            });
        }
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_9271b(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_29d44(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_81714(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_29d44(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_SpecialRPOStackFrame_ptr_SpecialRPOStackFrame_p_bfe1e(
        this: *mut Self,
        dst: *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
        src: *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
    ) {
        Self::emplace_at_SpecialRPOStackFrame_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_SpecialRPOStackFrame_ptr_SpecialRPOStackFrame_p_b343c(
        this: *mut Self,
        mut dst: *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
        mut src: *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
        src_end: *const TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
    ) {
        while (src as *const TurboshaftSpecialRPONumberer_SpecialRPOStackFrame) < src_end {
            Self::internal_MoveToNewStorage_SpecialRPOStackFrame_ptr_SpecialRPOStackFrame_p_bfe1e(this, dst, src);
            TurboshaftSpecialRPONumberer_SpecialRPOStackFrame::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_29d44(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::AllocateArray::<TurboshaftSpecialRPONumberer_SpecialRPOStackFrame>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::internal_MoveToNewStorage_SpecialRPOStackFrame_ptr_SpecialRPOStackFrame_p_b343c(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn emplace_at_SpecialRPOStackFrame_ptr(
        this: *mut Self,
        target: *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
        p1: *mut TurboshaftSpecialRPONumberer_SpecialRPOStackFrame,
    ) {
        TurboshaftSpecialRPONumberer_SpecialRPOStackFrame::ctor(target, p1);
    }
}

impl ZoneVector<LoopInfo> {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> base_Vector_02473<LoopInfo> {
        let ret_ = base_VectorOf_T_256_de741::<LoopInfo>(this);
        (*this).capacity_ = std::ptr::null_mut::<LoopInfo>();
        (*this).end_ = std::ptr::null_mut::<LoopInfo>();
        (*this).data_ = (*this).end_;
        ret_
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref_i32_ref_5585(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut i32,
        args_4: *mut i32,
        args_5: *mut u16,
        args_6: *mut i32,
        args_7: *mut *mut Zone,
    ) -> *mut LoopInfo {
        Self::internal_EnsureOneMoreCapacity_835f7(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        LoopInfo::ctor_i32_i32_i32_i32_i32_i32_Zone_ptr(
            ptr,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5 as i32,
            *args_6,
            *args_7,
        );
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_835f7(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_f869e(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_eb45f(
        this: *mut Self,
        dst: *mut LoopInfo,
        src: *mut LoopInfo,
    ) {
        Self::internal_emplace_at_LoopInfo_ptr_LoopInfo_ref_594_1f386(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_LoopInfo_ptr_2633c(
        this: *mut Self,
        mut dst: *mut LoopInfo,
        mut src: *mut LoopInfo,
        src_end: *const LoopInfo,
    ) {
        while (src as *const LoopInfo) < src_end {
            Self::internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_eb45f(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_f869e(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<LoopInfo>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::internal_MoveToNewStorage_LoopInfo_ptr_LoopInfo_ptr_LoopInfo_ptr_2633c(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_LoopInfo_ptr_LoopInfo_ref_594_1f386(
        this: *mut Self,
        target: *mut LoopInfo,
        p1: *mut LoopInfo,
    ) {
        LoopInfo::ctor(target, p1);
    }
}

impl ZoneVector_pair_Phi_ptr_Key {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut pair<*mut Phi, Key>>(&raw mut (*this).data_, &raw mut (*other).data_);
        __Cr_swap_T_T_41_4e003::<*mut pair<*mut Phi, Key>>(&raw mut (*this).end_, &raw mut (*other).end_);
        __Cr_swap_T_T_41_4e003::<*mut pair<*mut Phi, Key>>(&raw mut (*this).capacity_, &raw mut (*other).capacity_);
    }
}

impl<T: Copy> ZoneVector<*const T> {
    #[inline]
    pub unsafe fn internal_resize_usize_edcb1(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, std::ptr::null::<T>());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<SourcePosition> {
    #[inline]
    pub unsafe fn internal_resize_usize_056fb(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(
                this,
                p,
                SourcePosition::new(kNoSourcePosition, SourcePosition::kNotInlined),
            );
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<InstructionOperand> {
    #[inline]
    pub unsafe fn internal_resize_usize_2138a(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, InstructionOperand::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<PushParameter> {
    #[inline]
    pub unsafe fn internal_resize_usize_3ee3e(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(
                this,
                p,
                PushParameter::new(OpIndex::new(), LinkageLocation::ForAnyRegister(MachineType::None_())),
            );
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<SimplifiedLoweringVerifier_PerNodeData> {
    #[inline]
    pub unsafe fn internal_resize_usize_ce6cc(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, SimplifiedLoweringVerifier_PerNodeData::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<BlockIndex> {
    #[inline]
    pub unsafe fn internal_resize_usize_46dea(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, BlockIndex::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<MaybeRegisterRepresentation> {
    #[inline]
    pub unsafe fn internal_resize_usize_4e789(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, MaybeRegisterRepresentation::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl internal_ZoneVector_MaybeSnapshot_60161 {
    #[inline]
    pub unsafe fn internal_resize_usize_7c709(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(
                this,
                p,
                SnapshotTable_MaybeSnapshot::<*const ValueNode, NoKeyData>::new(),
            );
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<Type> {
    #[inline]
    pub unsafe fn internal_resize_usize_3fb80(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::emplace_at(this, p);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }

    #[inline]
    pub unsafe fn emplace_at(this: *mut Self, target: *mut Type) { Type::ctor(target); }
}

impl ZoneVector<V<Any>> {
    #[inline]
    pub unsafe fn internal_resize_usize_010b1(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, V::<Any>::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector<BytecodeLabel> {
    #[inline]
    pub unsafe fn internal_resize_usize_c71b0(this: *mut Self, new_size: usize) {
        Self::internal_EnsureCapacity_usize_0c955(this, new_size);
        let new_end = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::internal_emplace_at_T_T_594_72c1d(this, p, BytecodeLabel::new());
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector_pair_i32_i32 {
    #[inline]
    pub unsafe fn assign_pair_i32_i32_ref(this: *mut Self, new_size: usize, value: *const pair<i32, i32>) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data_.add(new_size);
            let assignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::internal_CopyingOverwrite_T_T_5dae1(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage(this, p, value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::internal_clear_b4641(this);
            Self::internal_EnsureCapacity_usize_8b0af(this, new_size);
            let new_end = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_T_T_594_72c1d(this, p, *value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }
}

impl<T: Copy, U: Copy> ZoneVector<pair<T, U>> {
    #[inline]
    pub unsafe fn internal_reserve_usize_6018d(this: *mut Self, new_cap: usize) {
        Self::internal_EnsureCapacity_usize_8b0af(this, new_cap);
    }

    #[inline]
    pub unsafe fn emplace_back_T(this: *mut Self, args: *mut T, args_2: *mut U) -> *mut pair<T, U> {
        Self::internal_EnsureOneMoreCapacity_fba5d(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, pair::<T, U>::__Cr_new_T_T_155_a811d(*args, *args_2));
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureCapacity_usize_8b0af(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::internal_Grow_usize_1ddb7(this, minimum);
    }
}

impl ZoneVector<ElementAccessInfo> {
    #[inline]
    pub unsafe fn push_back_ElementAccessInfo_ref(this: *mut Self, value: *const ElementAccessInfo) {
        Self::internal_EnsureOneMoreCapacity_0577d(this);
        let v_1 = (*this).end_;
        (*this).end_ = v_1.add(1);
        Self::internal_emplace_at_ElementAccessInfo_ptr_ElementAccessInfo_ref_594_1067e(this, v_1, value);
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_0577d(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_7dfcb(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_ElementAccessInfo_ptr_ElementAccessInfo_ptr(
        this: *mut Self,
        dst: *mut ElementAccessInfo,
        src: *mut ElementAccessInfo,
    ) {
        Self::internal_emplace_at_ElementAccessInfo_ptr_ElementAccessInfo_ref_594_79bfe(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_ElementAccessInfo_ptr_ElementAccessInfo_ptr_Ele(
        this: *mut Self,
        mut dst: *mut ElementAccessInfo,
        mut src: *mut ElementAccessInfo,
        src_end: *const ElementAccessInfo,
    ) {
        while (src as *const ElementAccessInfo) < src_end {
            Self::MoveToNewStorage_ElementAccessInfo_ptr_ElementAccessInfo_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_7dfcb(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<ElementAccessInfo>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_ElementAccessInfo_ptr_ElementAccessInfo_ptr_Ele(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_ElementAccessInfo_ptr_ElementAccessInfo_ref_594_1067e(
        this: *mut Self,
        target: *mut ElementAccessInfo,
        p1: *const ElementAccessInfo,
    ) {
        ElementAccessInfo::compiler_ctor_ElementAccessInfo_ref_b2bd2(target, p1);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_ElementAccessInfo_ptr_ElementAccessInfo_ref_594_79bfe(
        this: *mut Self,
        target: *mut ElementAccessInfo,
        p1: *mut ElementAccessInfo,
    ) {
        ElementAccessInfo::compiler_ctor_ElementAccessInfo_ref_e5dbb(target, p1);
    }
}

impl ZoneVector<LoopTree_Loop> {
    #[inline]
    pub unsafe fn push_back_Loop_ref(this: *mut Self, value: *mut LoopTree_Loop) {
        Self::emplace_back_Loop(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back_Loop(this: *mut Self, args: *mut LoopTree_Loop) -> *mut LoopTree_Loop {
        Self::internal_EnsureOneMoreCapacity_3e80c(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        LoopTree_Loop::ctor(ptr, args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_3e80c(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_852fb(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_Loop_ptr_Loop_ptr(
        this: *mut Self,
        dst: *mut LoopTree_Loop,
        src: *mut LoopTree_Loop,
    ) {
        Self::emplace_at_Loop_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_Loop_ptr_Loop_ptr_Loop_ptr(
        this: *mut Self,
        mut dst: *mut LoopTree_Loop,
        mut src: *mut LoopTree_Loop,
        src_end: *const LoopTree_Loop,
    ) {
        while (src as *const LoopTree_Loop) < src_end {
            Self::MoveToNewStorage_Loop_ptr_Loop_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_852fb(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<LoopTree_Loop>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_Loop_ptr_Loop_ptr_Loop_ptr(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn emplace_at_Loop_ptr(this: *mut Self, target: *mut LoopTree_Loop, p1: *mut LoopTree_Loop) {
        LoopTree_Loop::ctor(target, p1);
    }
}

impl ZoneVector<WasmModuleBuilder_WasmDataSegment> {
    #[inline]
    pub unsafe fn push_back_WasmDataSegment_ref(this: *mut Self, value: *mut WasmModuleBuilder_WasmDataSegment) {
        Self::emplace_back_WasmDataSegment(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back_WasmDataSegment(
        this: *mut Self,
        args: *mut WasmModuleBuilder_WasmDataSegment,
    ) -> *mut WasmModuleBuilder_WasmDataSegment {
        Self::internal_EnsureOneMoreCapacity_0fcc4(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        WasmModuleBuilder_WasmDataSegment::wasm_ctor_WasmDataSegment_ref_d946f(ptr, args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_0fcc4(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_14525(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_WasmDataSegment_ptr_WasmDataSegment_ptr(
        this: *mut Self,
        dst: *mut WasmModuleBuilder_WasmDataSegment,
        src: *mut WasmModuleBuilder_WasmDataSegment,
    ) {
        Self::emplace_at_WasmDataSegment_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_WasmDataSegment_ptr_WasmDataSegment_ptr_WasmDat(
        this: *mut Self,
        mut dst: *mut WasmModuleBuilder_WasmDataSegment,
        mut src: *mut WasmModuleBuilder_WasmDataSegment,
        src_end: *const WasmModuleBuilder_WasmDataSegment,
    ) {
        while (src as *const WasmModuleBuilder_WasmDataSegment) < src_end {
            Self::MoveToNewStorage_WasmDataSegment_ptr_WasmDataSegment_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_14525(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<WasmModuleBuilder_WasmDataSegment>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_WasmDataSegment_ptr_WasmDataSegment_ptr_WasmDat(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn emplace_at_WasmDataSegment_ptr(
        this: *mut Self,
        target: *mut WasmModuleBuilder_WasmDataSegment,
        p1: *mut WasmModuleBuilder_WasmDataSegment,
    ) {
        WasmModuleBuilder_WasmDataSegment::wasm_ctor_WasmDataSegment_ref_d946f(target, p1);
    }
}

impl ZoneVector<WasmModuleBuilder_WasmElemSegment> {
    #[inline]
    pub unsafe fn push_back_WasmElemSegment_ref(this: *mut Self, value: *mut WasmModuleBuilder_WasmElemSegment) {
        Self::emplace_back_WasmElemSegment(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back_WasmElemSegment(
        this: *mut Self,
        args: *mut WasmModuleBuilder_WasmElemSegment,
    ) -> *mut WasmModuleBuilder_WasmElemSegment {
        Self::internal_EnsureOneMoreCapacity_f54ec(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        WasmModuleBuilder_WasmElemSegment::ctor(ptr, args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_f54ec(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_c71e2(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_WasmElemSegment_ptr_WasmElemSegment_ptr(
        this: *mut Self,
        dst: *mut WasmModuleBuilder_WasmElemSegment,
        src: *mut WasmModuleBuilder_WasmElemSegment,
    ) {
        Self::emplace_at_WasmElemSegment_ptr(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn MoveToNewStorage_WasmElemSegment_ptr_WasmElemSegment_ptr_WasmEle(
        this: *mut Self,
        mut dst: *mut WasmModuleBuilder_WasmElemSegment,
        mut src: *mut WasmModuleBuilder_WasmElemSegment,
        src_end: *const WasmModuleBuilder_WasmElemSegment,
    ) {
        while (src as *const WasmModuleBuilder_WasmElemSegment) < src_end {
            Self::MoveToNewStorage_WasmElemSegment_ptr_WasmElemSegment_ptr(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_c71e2(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<WasmModuleBuilder_WasmElemSegment>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_WasmElemSegment_ptr_WasmElemSegment_ptr_WasmEle(
                this,
                (*this).data_,
                old_data,
                old_end,
            );
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn emplace_at_WasmElemSegment_ptr(
        this: *mut Self,
        target: *mut WasmModuleBuilder_WasmElemSegment,
        p1: *mut WasmModuleBuilder_WasmElemSegment,
    ) {
        WasmModuleBuilder_WasmElemSegment::ctor(target, p1);
    }
}

impl ZoneVector_37e7 {
    #[inline]
    pub unsafe fn emplace_back_Simd128ShuffleOp_ptr_ref(
        this: *mut Self,
        args: *mut *const Simd128ShuffleOp,
        args_2: *mut DemandedBytes,
    ) -> *mut pair<*const Operation, DemandedBytes> {
        Self::internal_EnsureOneMoreCapacity_fba5d(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, pair::<*const Operation, DemandedBytes>::new_Simd128ShuffleOp_ptr_ref(*args, *args_2));
        ptr
    }
}

impl ZoneVector_pair_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn emplace_back_V_Any_OpIndex_ref(
        this: *mut Self,
        args: *mut V<Any>,
        args_2: *mut OpIndex,
    ) -> *mut pair<OpIndex, OpIndex> {
        Self::internal_EnsureOneMoreCapacity_fba5d(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, pair::<OpIndex, OpIndex>::__Cr_new_T_T_155_5f313::<Any>(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn insert_76dc(
        this: *mut Self,
        pos: *const pair<OpIndex, OpIndex>,
        first: *mut pair<OpIndex, OpIndex>,
        last: *mut pair<OpIndex, OpIndex>,
    ) -> *mut pair<OpIndex, OpIndex> {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion_pair_OpIndex_OpIndex_ptr(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_pair_OpIndex_OpIndex_ptr(this, position, first, first.add(assignable));
        Self::internal_CopyToNewStorage_T_T_T_5ef1f(this, position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline(always)]
    pub unsafe fn MovingOverwrite_pair_OpIndex_OpIndex_ptr(
        this: *mut Self,
        dst: *mut pair<OpIndex, OpIndex>,
        src: *mut pair<OpIndex, OpIndex>,
    ) {
        pair::<OpIndex, OpIndex>::__Cr_op_assign_T_a1b69(dst, src);
    }

    #[inline(always)]
    pub unsafe fn CopyingOverwrite_pair_OpIndex_OpIndex_ptr(
        this: *mut Self,
        mut dst: *mut pair<OpIndex, OpIndex>,
        mut src: *const pair<OpIndex, OpIndex>,
        src_end: *const pair<OpIndex, OpIndex>,
    ) {
        while src < src_end {
            Self::internal_CopyingOverwrite_T_T_5dae1(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn PrepareForInsertion_pair_OpIndex_OpIndex_ptr(
        this: *mut Self,
        pos: *const pair<OpIndex, OpIndex>,
        count: usize,
        assignable: *mut usize,
    ) -> *mut pair<OpIndex, OpIndex> {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray::<pair<OpIndex, OpIndex>>((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::internal_MoveToNewStorage_T_T_T_115bb(this, (*this).data_, old_data, pos);
                Self::internal_MoveToNewStorage_T_T_T_115bb(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut pair<OpIndex, OpIndex>,
                    old_end,
                );
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::internal_MoveToNewStorage_T_T_107b9(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            while src as *const pair<OpIndex, OpIndex> > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite_pair_OpIndex_OpIndex_ptr(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }
}

impl ZoneVector_pair_ModuleTypeIndex_u32 {
    #[inline]
    pub unsafe fn emplace_back_ModuleTypeIndex_ref_i32_ref(
        this: *mut Self,
        args: *mut ModuleTypeIndex,
        args_2: *mut i32,
    ) -> *mut pair<ModuleTypeIndex, u32> {
        Self::internal_EnsureOneMoreCapacity_fba5d(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, pair::<ModuleTypeIndex, u32>::__Cr_new_T_i32_ref_155_6ed85(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ConditionalChain_ConditionalChainEntry> {
    #[inline]
    pub unsafe fn emplace_back_efa7(
        this: *mut Self,
        args: *mut *mut Expression,
        args_2: *mut *mut Expression,
        args_3: *mut i32,
    ) -> *mut ConditionalChain_ConditionalChainEntry {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, ConditionalChain_ConditionalChainEntry::new(*args, *args_2, *args_3));
        ptr
    }
}

impl ZoneVector<FrameTranslationBuilder_Instruction> {
    #[inline]
    pub unsafe fn emplace_back_ba55(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut SignedOperand,
        args_5: *mut UnsignedOperand,
        args_6: *mut SignedOperand,
        args_7: *mut SignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilder_Instruction::new_SignedOperand_38cc(
                *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7,
            ),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ebfc(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut SignedOperand,
        args_5: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilder_Instruction::new_SignedOperand_0a4f(*args, *args_2, *args_3, *args_4, *args_5),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_0e3a(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut UnsignedOperand,
        args_5: *mut SignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilder_Instruction::new_SignedOperand_cfbd(*args, *args_2, *args_3, *args_4, *args_5),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_6203(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilder_Instruction::new_SignedOperand_72f5(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_c0ba(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilder_Instruction::new_SignedOperand_SignedOperand(*args, *args_2, *args_3));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_0169(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut UnsignedOperand,
        args_4: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilder_Instruction::new_SignedOperand_caf6(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_eb21(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilder_Instruction::new_SignedOperand_UnsignedOperand(*args, *args_2, *args_3),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_5370(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilder_Instruction::new_SignedOperand(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_5da9(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SmallUnsignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilder_Instruction::new_SmallUnsignedOperand(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_941b(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut UnsignedOperand,
        args_3: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilder_Instruction::new_UnsignedOperand_UnsignedOperand(*args, *args_2, *args_3),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_TranslationOpcode_ref(
        this: *mut Self,
        args: *mut TranslationOpcode,
    ) -> *mut FrameTranslationBuilder_Instruction {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilder_Instruction::new(*args));
        ptr
    }
}

impl ZoneVector<NaryOperation_NaryOperationEntry> {
    #[inline]
    pub unsafe fn emplace_back_Expression_ptr_ref_i32_ref(
        this: *mut Self,
        args: *mut *mut Expression,
        args_2: *mut i32,
    ) -> *mut NaryOperation_NaryOperationEntry {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, NaryOperation_NaryOperationEntry::new(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ZoneVector<bool>> {
    #[inline]
    pub unsafe fn emplace_back_i32_Zone_ptr_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Zone,
    ) -> *mut ZoneVector<bool> {
        Self::internal_EnsureOneMoreCapacity_56755(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<bool>::internal_new_usize_Zone_ptr_4a3b9(*args as usize, *args_2));
        ptr
    }
}

impl ZoneVector<ZoneVector<OpIndex>> {
    #[inline]
    pub unsafe fn emplace_back_Zone_ptr_ref(this: *mut Self, args: *mut *mut Zone) -> *mut ZoneVector<OpIndex> {
        Self::internal_EnsureOneMoreCapacity_56755(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<OpIndex>::new(*args));
        ptr
    }
}

impl ZoneVector<CodeGenerator_EffectHandlerInfo> {
    #[inline]
    pub unsafe fn emplace_back_eab1(
        this: *mut Self,
        args: *mut EffectHandlerTagIndex,
        args_2: *mut *mut rt::c_void,
        args_3: *mut i32,
        args_4: *mut CanonicalTypeIndex,
    ) -> *mut CodeGenerator_EffectHandlerInfo {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, CodeGenerator_EffectHandlerInfo::new(*args, std::ptr::null_mut::<Label>(), *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_f4a4(
        this: *mut Self,
        args: *mut EffectHandlerTagIndex,
        args_2: *mut *mut Label,
        args_3: *mut i32,
        args_4: *mut CanonicalTypeIndex,
    ) -> *mut CodeGenerator_EffectHandlerInfo {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, CodeGenerator_EffectHandlerInfo::new(*args, *args_2, *args_3, *args_4));
        ptr
    }
}

impl ZoneVector<DemandedByteAnalysis_MultiUserBits> {
    #[inline]
    pub unsafe fn emplace_back_02c3(
        this: *mut Self,
        args: *mut *const Operation,
        args_2: *mut DemandedByteAnalysis_DemandState,
        args_3: *mut i32,
    ) -> *mut DemandedByteAnalysis_MultiUserBits {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, DemandedByteAnalysis_MultiUserBits::new(*args, *args_2, *args_3 as u32));
        ptr
    }
}

impl ZoneVector<StraightForwardRegisterAllocator_BlockPatch> {
    #[inline]
    pub unsafe fn emplace_back_isize_Node_ptr_ref(
        this: *mut Self,
        args: *mut isize,
        args_2: *mut *mut crate::src::maglev::maglev_ir::Node,
    ) -> *mut StraightForwardRegisterAllocator_BlockPatch {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, {
            let mut v_3 = rt::room!(StraightForwardRegisterAllocator_BlockPatch);
            v_3.diff = *args;
            v_3.new_node = *args_2;
            v_3
        });
        ptr
    }
}

impl ZoneVector<TypeDefinition> {
    #[inline]
    pub unsafe fn emplace_back_3da3(
        this: *mut Self,
        args: *mut *const Signature<ValueType>,
        args_2: *mut ModuleTypeIndex,
        args_3: *mut bool,
        args_4: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> *mut TypeDefinition {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, TypeDefinition::new_FunctionSig_ptr(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_8858(
        this: *mut Self,
        args: *mut *mut ArrayType,
        args_2: *mut ModuleTypeIndex,
        args_3: *mut bool,
        args_4: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> *mut TypeDefinition {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, TypeDefinition::new_ArrayType_ptr(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_f4de(
        this: *mut Self,
        args: *mut *mut StructType,
        args_2: *mut ModuleTypeIndex,
        args_3: *mut bool,
        args_4: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> *mut TypeDefinition {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, TypeDefinition::new_StructType_ptr(*args, *args_2, *args_3, *args_4));
        ptr
    }
}

impl ZoneVector<WasmCodeRange> {
    #[inline]
    pub unsafe fn emplace_back_u32_ref_u32(this: *mut Self, args: *mut u32, args_2: *mut u32) -> *mut WasmCodeRange {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, WasmCodeRange::new_i32(*args as i32, *args_2 as i32));
        ptr
    }
}

impl ZoneVector<WasmModuleBuilder_RecGroup> {
    #[inline]
    pub unsafe fn emplace_back_u32_ref_u32_ref(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilder_RecGroup {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, {
            let mut v_3 = rt::room!(WasmModuleBuilder_RecGroup);
            v_3.start_index = *args;
            v_3.size = *args_2;
            v_3
        });
        ptr
    }
}

impl ZoneVector<WasmModuleBuilder_WasmElemSegment_Entry> {
    #[inline]
    pub unsafe fn emplace_back_Kind_i32(
        this: *mut Self,
        args: *mut WasmModuleBuilder_WasmElemSegment_Entry_Kind,
        args_2: *mut i32,
    ) -> *mut WasmModuleBuilder_WasmElemSegment_Entry {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, WasmModuleBuilder_WasmElemSegment_Entry::new(*args, *args_2 as u32));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_Kind_ref(
        this: *mut Self,
        args: *mut WasmModuleBuilder_WasmElemSegment_Entry_Kind,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilder_WasmElemSegment_Entry {
        Self::internal_EnsureOneMoreCapacity_82ce5(this);
        let ptr = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, WasmModuleBuilder_WasmElemSegment_Entry::new(*args, *args_2));
        ptr
    }
}

impl ZoneVector<*mut Node> {
    #[inline]
    pub unsafe fn insert_const_iterator_a08e(
        this: *mut Self,
        pos: *const *mut Node,
        mut first: Node_Uses_const_iterator,
        last: Node_Uses_const_iterator,
    ) -> *mut *mut Node {
        let position: *mut *mut Node;
        if pos == Self::end(this) as *const *mut Node {
            position = (*this).end_;
            while first.op_ne(last) {
                Self::internal_EnsureOneMoreCapacity_82ce5(this);
                let v_1 = (*this).end_;
                (*this).end_ = v_1.add(1);
                Self::internal_emplace_at_T_T_594_72c1d(
                    this,
                    v_1,
                    Node_Uses_const_iterator::op_post_inc(&raw mut first, 0).op_deref(),
                );
            }
        } else {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        position
    }
}

pub const kMinCapacity: usize = 2;

impl<T: Copy> ZoneVector<ZoneVector<T>> {
    #[inline(always)]
    pub unsafe fn internal_EnsureOneMoreCapacity_56755(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::internal_Grow_usize_fa541(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_T_T_fea15(
        this: *mut Self,
        dst: *mut ZoneVector<T>,
        src: *mut ZoneVector<T>,
    ) {
        Self::internal_emplace_at_T_T_594_3cd89(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn internal_MoveToNewStorage_T_T_T_c7719(
        this: *mut Self,
        mut dst: *mut ZoneVector<T>,
        mut src: *mut ZoneVector<T>,
        src_end: *const ZoneVector<T>,
    ) {
        while (src as *const ZoneVector<T>) < src_end {
            Self::internal_MoveToNewStorage_T_T_fea15(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn internal_Grow_usize_fa541(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray::<ZoneVector<T>>((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::internal_MoveToNewStorage_T_T_T_c7719(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_T_T_594_3cd89(
        this: *mut Self,
        target: *mut ZoneVector<T>,
        other: *mut ZoneVector<T>,
    ) {
        ZoneVector::<T>::internal_ctor_T_526a1(target, other);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_T_T_594_463db(
        this: *mut Self,
        target: *mut ZoneVector<T>,
        other: *const ZoneVector<T>,
    ) {
        ZoneVector::<T>::internal_ctor_T_c54d3(target, other);
    }
}

impl<T: Copy> ZoneVector<pair<T, T>> {
    #[inline(always)]
    pub unsafe fn internal_CopyingOverwrite_T_T_5dae1(this: *mut Self, dst: *mut pair<T, T>, src: *const pair<T, T>) {
        pair::<T, T>::__Cr_op_assign_T_137b1(dst, src);
    }
}

impl<T: Copy> ZoneVector<pair<T, OpIndex>> {
    #[inline(always)]
    pub unsafe fn internal_CopyToNewStorage_T_T_T_5ef1f(
        this: *mut Self,
        mut dst: *mut pair<T, OpIndex>,
        mut src: *const pair<T, OpIndex>,
        src_end: *const pair<T, OpIndex>,
    ) {
        while src < src_end {
            Self::CopyToNewStorage(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

pub unsafe fn op_eq_u16(lhs: *const ZoneVector<u16>, rhs: *const ZoneVector<u16>) -> bool {
    __Cr_equal_T_T_T_T_315_943d9::<u16>(
        ZoneVector::<u16>::begin_const(lhs),
        ZoneVector::<u16>::end_const(lhs),
        ZoneVector::<u16>::begin_const(rhs),
        ZoneVector::<u16>::end_const(rhs),
    )
}

pub unsafe fn op_lt_u16(lhs: *const ZoneVector<u16>, rhs: *const ZoneVector<u16>) -> bool {
    lexicographical_compare_const_u16_ptr_const_u16_ptr(
        ZoneVector::<u16>::begin_const(lhs),
        ZoneVector::<u16>::end_const(lhs),
        ZoneVector::<u16>::begin_const(rhs),
        ZoneVector::<u16>::end_const(rhs),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet<T, GetIntrusiveSetIndex> {
    pub base: IntrusiveSet<T, GetIntrusiveSetIndex>,
}

pub type ZoneIntrusiveSet_Variable_ba28 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<AssertTypesReducer_be4f>,
>;

pub type ZoneIntrusiveSet_Variable_d884 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BlockInstrumentationReducer_813f>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_818f = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<BranchEliminationReducer<EmitProjectionReducer_a72d>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_594a = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2c3b_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_1e59 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<EmitProjectionReducer_6aec>>,
>;

pub type ZoneIntrusiveSet_Variable_2c93 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_17bd_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_47ef = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<DuplicationOptimizationReducer<EmitProjectionReducer_1d92>>,
>;

#[cfg(feature = "builtins")]
pub type ZoneIntrusiveSet_Variable_3d75 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_5904>,
>;

pub type ZoneIntrusiveSet_Variable_8b2a = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_cfa1>,
>;

pub type ZoneIntrusiveSet_Variable_617a = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_e842>,
>;

pub type ZoneIntrusiveSet_Variable_f438 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_06b8>,
>;

pub type ZoneIntrusiveSet_Variable_ed6b = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_a479>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_55ac = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer_dbf2>,
>;

pub type ZoneIntrusiveSet_Variable_a480 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_cea4 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducer_c194>>,
>;

pub type ZoneIntrusiveSet_Variable_15b0 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer_84c6>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_13a7 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<InstructionSelectionNormalizationReducer<EmitProjectionReducer_3397>>,
>;

pub type ZoneIntrusiveSet_Variable_dd35 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LateEscapeAnalysisReducer_fa49>,
>;

pub type ZoneIntrusiveSet_Variable_268f = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_60fb_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_50a4 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<
        turboshaft_LateLoadEliminationReducer_5058f<EmitProjectionReducer_6235>,
    >,
>;

pub type ZoneIntrusiveSet_Variable_140f = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_2da5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_65b9 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoadStoreSimplificationReducer<EmitProjectionReducer_5868>>,
>;

pub type ZoneIntrusiveSet_Variable_fe6f = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_6376_GetActiveLoopVariablesIndex,
>;

pub type ZoneIntrusiveSet_Variable_703c = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopOptimizationReducer_e641>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_69ab = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_ec23>,
>;

pub type ZoneIntrusiveSet_Variable_3373 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopPeelingReducer_c5ed>,
>;

pub type ZoneIntrusiveSet_Variable_7752 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1>>,
>;

pub type ZoneIntrusiveSet_Variable_53ed = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_3a4a = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducer_4497>>,
>;

pub type ZoneIntrusiveSet_Variable_b641 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_4207>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_579b = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer<EmitProjectionReducer_c39a>>,
>;

pub type ZoneIntrusiveSet_Variable_ac33 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_e806_GetActiveLoopVariablesIndex,
>;

pub type ZoneIntrusiveSet_Variable_73b2 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MachineOptimizationReducer_de0b>,
>;

pub type ZoneIntrusiveSet_Variable_9603 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<MaglevAssertTypesReducer_48ed>,
>;

pub type ZoneIntrusiveSet_Variable_79ce = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_44b5_GetActiveLoopVariablesIndex,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_fc5a = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducer_31bb>>,
>;

pub type ZoneIntrusiveSet_Variable_31b0 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<SelectLoweringReducer_4c77>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_7829 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<StoreStoreEliminationReducer<EmitProjectionReducer_89b7>>,
>;

pub type ZoneIntrusiveSet_Variable_f86f = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<TypedOptimizationsReducer_5b99>,
>;

pub type ZoneIntrusiveSet_Variable_9da9 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmInJSInliningReducer_25a5>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSet_Variable_4944 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<EmitProjectionReducer_a2c5>>,
>;

pub type ZoneIntrusiveSet_Variable_6bcf = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer_50fe>>,
>;

pub type ZoneIntrusiveSet_Variable_808e = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_71aa_GetActiveLoopVariablesIndex,
>;

pub type ZoneIntrusiveSet_Variable_7b82 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>,
>;

pub type ZoneIntrusiveSet_Variable_5660 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmRevecReducer_77c2>,
>;

pub type ZoneIntrusiveSet_Variable_82f2 = ZoneIntrusiveSet<
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    VariableReducer_GetActiveLoopVariablesIndex<WasmShuffleReducer_c6d1>,
>;

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    ZoneIntrusiveSet<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, index_functor: GetIntrusiveSetIndex) {
        IntrusiveSet::<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>, GetIntrusiveSetIndex>::ctor(
            this as *mut IntrusiveSet<
                SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>,
                GetIntrusiveSetIndex,
            >,
            &mut ZoneVector::<SnapshotTableKey<T, U, turboshaft_SnapshotTableEntry_13633<T, U>>>::new(zone),
            index_functor,
        );
    }
}

/// A wrapper subclass for std::deque to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneDeque<T> {
    pub base: __Cr_deque_ed089<T>,
}

impl rt::Destroy for ZoneDeque<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<i32>) { ZoneDeque::<i32>::dtor::<128, 128>(this) }
}

impl<T: Copy> ZoneDeque<T> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self { base: rt::room::<__Cr_deque_ed089<T>>() };
        __Cr_deque_ed089::<T>::__Cr_ctor_T_cf5d3(
            &raw mut this as *mut __Cr_deque_ed089<T>,
            p1 as *mut __Cr_deque_ed089<T>,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor<const N: usize, const M: isize>(this: *mut Self) {
        __Cr_deque_ed089::<T>::dtor::<N, M>(this as *mut __Cr_deque_ed089<T>);
    }

    /// Constructs an empty deque.
    #[inline]
    pub unsafe fn new_Zone_ptr(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room::<__Cr_deque_ed089<T>>() };
        __Cr_deque_ed089::<T>::__Cr_ctor_T_85f6d(
            &raw mut this as *mut __Cr_deque_ed089<T>,
            RecyclingZoneAllocator::<T>::new(zone),
        );
        this
    }
}

pub type ZoneDeque_8f52 = ZoneDeque<pair<*const PendingAssessment, i32>>;

impl rt::Destroy for ZoneDeque_8f52 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque_8f52) { ZoneDeque_8f52::dtor::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<usize>) { ZoneDeque::<usize>::dtor::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<Handle<Module_InState_SourceTextModule_5_6>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<Handle<Module_InState_SourceTextModule_5_6>>) {
        ZoneDeque::<Handle<Module_InState_SourceTextModule_5_6>>::dtor::<64, 64>(this)
    }
}

impl rt::Destroy for ZoneDeque<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<*mut BasicBlock>) { ZoneDeque::<*mut BasicBlock>::dtor::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>) {
        ZoneDeque::<BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>::dtor::<64, 64>(this)
    }
}

impl rt::Destroy for ZoneDeque<BytecodeGraphBuilder_ExceptionHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<BytecodeGraphBuilder_ExceptionHandler>) {
        ZoneDeque::<BytecodeGraphBuilder_ExceptionHandler>::dtor::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>) {
        ZoneDeque::<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>::dtor::<12, 12>(this)
    }
}

impl rt::Destroy for ZoneDeque<ControlEquivalence_DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<ControlEquivalence_DFSStackEntry>) {
        ZoneDeque::<ControlEquivalence_DFSStackEntry>::dtor::<9, 9>(this)
    }
}

impl rt::Destroy for ZoneDeque<EffectGraphReducer_NodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<EffectGraphReducer_NodeState>) {
        ZoneDeque::<EffectGraphReducer_NodeState>::dtor::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<GraphReducer_NodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<GraphReducer_NodeState>) {
        ZoneDeque::<GraphReducer_NodeState>::dtor::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<*mut Node>) { ZoneDeque::<*mut Node>::dtor::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<RepresentationSelector_NodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RepresentationSelector_NodeState>) {
        ZoneDeque::<RepresentationSelector_NodeState>::dtor::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RpoNumber>) { ZoneDeque::<RpoNumber>::dtor::<128, 128>(this) }
}

#[cfg(feature = "unittests")]
pub type internal_ZoneDeque_SnapshotData_651fe =
    ZoneDeque<SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>>;

pub type internal_ZoneDeque_SnapshotData_8367f = ZoneDeque<SnapshotTable_SnapshotData<bool, NoKeyData>>;

pub type internal_ZoneDeque_SnapshotData_3185c = ZoneDeque<SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type internal_ZoneDeque_SnapshotData_c81f6 =
    ZoneDeque<SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type internal_ZoneDeque_SnapshotData_35bbf = ZoneDeque<SnapshotTable_SnapshotData<i32, NoKeyData>>;

pub type internal_ZoneDeque_SnapshotData_e4855 = ZoneDeque<SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

pub type internal_ZoneDeque_SnapshotData_1a2bc = ZoneDeque<SnapshotTable_SnapshotData<OpIndex, KeyData>>;

pub type internal_ZoneDeque_SnapshotData_62a7e = ZoneDeque<SnapshotTable_SnapshotData<OpIndex, VariableData>>;

pub type internal_ZoneDeque_SnapshotData_b5596 = ZoneDeque<
    SnapshotTable_SnapshotData<OpIndex, crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData>,
>;

pub type internal_ZoneDeque_SnapshotData_eb041 =
    ZoneDeque<SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type internal_ZoneDeque_SnapshotData_4eb4e = ZoneDeque<SnapshotTable_SnapshotData<Type, NoKeyData>>;

pub type internal_ZoneDeque_SnapshotData_fc52f = ZoneDeque<SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

pub type internal_ZoneDeque_SnapshotData_050a7 = ZoneDeque<SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

pub type internal_ZoneDeque_SnapshotData_cbfbb = ZoneDeque<SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneDeque_SnapshotTableEntry_bool_KeyData = ZoneDeque<
    turboshaft_SnapshotTableEntry_13633<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "unittests")]
pub type ZoneDeque_SnapshotTableEntry_i32_Data =
    ZoneDeque<turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

pub type ZoneDeque_32bc = ZoneDeque<turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

pub type ZoneDeque_4a01 = ZoneDeque<turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

pub type ZoneDeque_a9d7 = ZoneDeque<
    turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

pub type ZoneDeque_14d2 =
    ZoneDeque<turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneDeque_fb3d = ZoneDeque<turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

impl rt::Destroy for ZoneDeque<MaglevGraphBuilder_HandlerTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<MaglevGraphBuilder_HandlerTableEntry>) {
        ZoneDeque::<MaglevGraphBuilder_HandlerTableEntry>::dtor::<64, 64>(this)
    }
}

/// A wrapper subclass for std::list to make it easy to construct one
/// that uses a zone allocator.
/// TODO(all): This should be renamed to ZoneList once we got rid of our own
/// home-grown ZoneList that actually is a ZoneVector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLinkedList<T> {
    pub base: __Cr_list_d117f<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl rt::Destroy for ZoneLinkedList<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneLinkedList<u32>) { ZoneLinkedList::<u32>::internal_dtor_69a63(this) }
}

impl<T: Copy> ZoneLinkedList<T> {
    #[inline]
    pub unsafe fn internal_dtor_69a63(this: *mut Self) {
        __Cr_list_d117f::<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>::__Cr_dtor_6f07f(
            this as *mut __Cr_list_d117f<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
        );
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        __Cr_list_d117f::<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>::ctor(
            this as *mut __Cr_list_d117f<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
            ZoneAllocator::<T>::new(zone),
        );
    }
}

impl ZoneLinkedList<FilterGroupsCompileVisitor_BFEntry> {
    #[inline]
    pub unsafe fn internal_dtor_75485(this: *mut Self) {
        list_BFEntry_ZoneAllocator_BFEntry::__Cr_dtor_9799c(this as *mut list_BFEntry_ZoneAllocator_BFEntry);
    }
}

/// A wrapper subclass for std::forward_list to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneForwardList<T> {
    pub base: forward_list<T, ZoneAllocator<T>, __Cr___forward_list_base_a0fe7<T>>,
}

impl<const N: i32> rt::Destroy for ZoneForwardList<Handle<internal_Module_InState_25c13<SourceTextModule, N>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneForwardList<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>) {
        ZoneForwardList::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::dtor(this)
    }
}

impl<const N: i32> ZoneForwardList<Handle<internal_Module_InState_25c13<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        forward_list::<
            Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
            ZoneAllocator<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
        >::__Cr_dtor_6b09f(
            this as *mut forward_list<
                Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
                ZoneAllocator<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
                __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >,
        );
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: forward_list::<
                Handle<internal_Module_InState_25c13<SourceTextModule, N>>,
                ZoneAllocator<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
                __Cr___forward_list_base_a0fe7<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>,
            >::new_T(
                ZoneAllocator::<Handle<internal_Module_InState_25c13<SourceTextModule, N>>>::new(zone)
            ),
        }
    }
}

/// A wrapper subclass for std::priority_queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCallSiteCandidates {
    pub base: priority_queue_64cc,
}

impl MaglevCallSiteCandidates {
    /// Constructs an empty list.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        priority_queue_64cc::ctor(
            this as *mut priority_queue_64cc,
            &rt::zeroed!(MaglevCallSiteInfoCompare),
            &mut ZoneVector::<*mut MaglevCallSiteInfo>::new(zone),
        );
    }
}

/// A wrapper subclass for std::queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneQueue<T> {
    pub base: queue<T, ZoneDeque<T>>,
}

pub type ZoneQueue_dbb9 = ZoneQueue<pair<*const PendingAssessment, i32>>;

impl rt::Destroy for ZoneQueue_dbb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue_dbb9) { ZoneQueue_dbb9::dtor::<32, 32>(this) }
}

impl<T: Copy> ZoneQueue<T> {
    #[inline]
    pub unsafe fn dtor<const N: usize, const M: isize>(this: *mut Self) {
        queue::<T, ZoneDeque<T>>::__Cr_dtor_eef3b::<N, M>(this as *mut queue<T, ZoneDeque<T>>);
    }

    /// Constructs an empty queue.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { queue::<T, ZoneDeque<T>>::new_T(&mut rt::scoped(ZoneDeque::<T>::new_Zone_ptr(zone)).0) } }
    }
}

impl rt::Destroy for ZoneQueue<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<*mut BasicBlock>) { ZoneQueue::<*mut BasicBlock>::dtor::<64, 64>(this) }
}

impl rt::Destroy for ZoneQueue<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<*mut Node>) { ZoneQueue::<*mut Node>::dtor::<64, 64>(this) }
}

/// A wrapper subclass for std::stack to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStack<T> {
    pub base: stack<T, ZoneDeque<T>>,
}

impl<T: Copy> ZoneStack<T> {
    #[inline]
    pub unsafe fn dtor<const N: usize, const M: isize>(this: *mut Self) {
        stack::<T, ZoneDeque<T>>::__Cr_dtor_7be97::<N, M>(this as *mut stack<T, ZoneDeque<T>>);
    }

    /// Constructs an empty stack.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { stack::<T, ZoneDeque<T>>::new_T(&mut rt::scoped(ZoneDeque::<T>::new_Zone_ptr(zone)).0) } }
    }
}

impl rt::Destroy for ZoneStack<Handle<Module_InState_SourceTextModule_5_6>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<Handle<Module_InState_SourceTextModule_5_6>>) {
        ZoneStack::<Handle<Module_InState_SourceTextModule_5_6>>::dtor::<64, 64>(this)
    }
}

impl rt::Destroy for ZoneStack<ControlEquivalence_DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<ControlEquivalence_DFSStackEntry>) {
        ZoneStack::<ControlEquivalence_DFSStackEntry>::dtor::<9, 9>(this)
    }
}

impl rt::Destroy for ZoneStack<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<*mut Node>) { ZoneStack::<*mut Node>::dtor::<64, 64>(this) }
}

impl rt::Destroy for ZoneStack<RepresentationSelector_NodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RepresentationSelector_NodeState>) {
        ZoneStack::<RepresentationSelector_NodeState>::dtor::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneStack<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RpoNumber>) { ZoneStack::<RpoNumber>::dtor::<128, 128>(this) }
}

/// A wrapper subclass for std::set to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneSet<K, Compare, T> {
    pub base: set<K, Compare, ZoneAllocator<K>, __Cr___tree_07227<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>,
    pub _of: std::marker::PhantomData<(K, Compare, T)>,
}

pub type ZoneSet_83d4 = ZoneSet<
    *const SourceTextModuleDescriptor_AstModuleRequest,
    SourceTextModuleDescriptor_ModuleRequestComparer,
    __Cr___tree_node_c55ed<
        *const SourceTextModuleDescriptor_AstModuleRequest,
        *const SourceTextModuleDescriptor_AstModuleRequest,
    >,
>;

pub type ZoneSet_const_Block_ptr_BlockCmp =
    ZoneSet<*const Block, LoopFinder_BlockCmp, __Cr___tree_node_c55ed<*const Block, *const Block>>;

impl rt::Destroy for ZoneSet_const_Block_ptr_BlockCmp {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet_const_Block_ptr_BlockCmp) {
        ZoneSet_const_Block_ptr_BlockCmp::internal_dtor_bd1c5(this)
    }
}

impl ZoneSet_const_Block_ptr_BlockCmp {
    #[inline]
    pub unsafe fn ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(this: *mut Self, p1: *const Self) {
        set_const_Block_ptr_0a45::ctor_set_const_Block_ptr_0a45_ref(
            this as *mut set_const_Block_ptr_0a45,
            p1 as *const set_const_Block_ptr_0a45,
        );
    }
}

impl<K: Copy, Compare: Copy> ZoneSet<K, Compare, __Cr___tree_node_c55ed<K, K>> {
    #[inline]
    pub unsafe fn internal_dtor_bd1c5(this: *mut Self) {
        set::<
            K,
            Compare,
            ZoneAllocator<K>,
            __Cr___tree_07227<K, Compare, ZoneAllocator<K>, ZoneAllocator<__Cr___tree_node_c55ed<K, K>>>,
        >::__Cr_dtor_b76b3(
            this as *mut set<
                K,
                Compare,
                ZoneAllocator<K>,
                __Cr___tree_07227<K, Compare, ZoneAllocator<K>, ZoneAllocator<__Cr___tree_node_c55ed<K, K>>>,
            >,
        );
    }
}

pub type ZoneSet_i32 = ZoneSet<i32, __Cr_less_755af<i32>, __Cr___tree_node_51565<i32, i32>>;

pub type ZoneSet_tuple_ValueNode_ptr_i32 = ZoneSet<
    tuple_ValueNode_ptr_i32,
    __Cr_less_755af<tuple_ValueNode_ptr_i32>,
    __Cr___tree_node_c55ed<tuple_ValueNode_ptr_i32, tuple_ValueNode_ptr_i32>,
>;

pub type ZoneSet_u32 = ZoneSet<u32, __Cr_less_755af<u32>, __Cr___tree_node_51565<u32, u32>>;

impl<K: Copy> ZoneSet<K, __Cr_less_755af<K>, __Cr___tree_node_51565<K, K>> {
    #[inline]
    pub unsafe fn internal_dtor_76297(this: *mut Self) {
        set::<
            K,
            __Cr_less_755af<K>,
            ZoneAllocator<K>,
            __Cr___tree_07227<K, __Cr_less_755af<K>, ZoneAllocator<K>, ZoneAllocator<__Cr___tree_node_51565<K, K>>>,
        >::__Cr_dtor_8fd71(
            this as *mut set<
                K,
                __Cr_less_755af<K>,
                ZoneAllocator<K>,
                __Cr___tree_07227<K, __Cr_less_755af<K>, ZoneAllocator<K>, ZoneAllocator<__Cr___tree_node_51565<K, K>>>,
            >,
        );
    }
}

pub type ZoneSet_8e61 = ZoneSet<
    Handle<SourceTextModule>,
    SourceTextModule_AsyncEvaluationOrdinalCompare,
    __tree_node_Handle_SourceTextModule_void_ptr,
>;

impl rt::Destroy for ZoneSet_8e61 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet_8e61) { ZoneSet_8e61::internal_dtor_bd1c5(this) }
}

pub type ZoneSet_Impl_ptr_ImplComparator = ZoneSet<
    *mut CodeAssemblerVariable_Impl,
    CodeAssemblerVariable_ImplComparator,
    __Cr___tree_node_c55ed<*mut CodeAssemblerVariable_Impl, *mut CodeAssemblerVariable_Impl>,
>;

pub type ZoneSet_9b87 =
    ZoneSet<InstructionOperand, OperandAsKeyLess, __Cr___tree_node_c55ed<InstructionOperand, InstructionOperand>>;

pub type ZoneSet_Candidate_CandidateCompare = ZoneSet<
    JSInliningHeuristic_Candidate,
    JSInliningHeuristic_CandidateCompare,
    __Cr___tree_node_c55ed<JSInliningHeuristic_Candidate, JSInliningHeuristic_Candidate>,
>;

pub type ZoneSet_Node_ptr =
    ZoneSet<*mut Node, __Cr_less_755af<*mut Node>, __Cr___tree_node_c55ed<*mut Node, *mut Node>>;

impl rt::Destroy for ZoneSet_Node_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet_Node_ptr) { ZoneSet_Node_ptr::internal_dtor_bd1c5(this) }
}

pub type ZoneSet_RpoNumber =
    ZoneSet<RpoNumber, __Cr_less_755af<RpoNumber>, __Cr___tree_node_51565<RpoNumber, RpoNumber>>;

impl rt::Destroy for ZoneSet_RpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet_RpoNumber) { ZoneSet_RpoNumber::internal_dtor_76297(this) }
}

pub type ZoneSet_OpIndex = ZoneSet<OpIndex, __Cr_less_755af<OpIndex>, __Cr___tree_node_51565<OpIndex, OpIndex>>;

pub type StoreInfoSet = ZoneSet<StoreLoadInfo<StoreOp>, StoreInfoCompare, __tree_node_StoreLoadInfo_StoreOp_void_ptr>;

impl rt::Destroy for StoreInfoSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreInfoSet) { StoreInfoSet::internal_dtor_bd1c5(this) }
}

pub type ZoneSet_InlinedAllocation_ptr = ZoneSet<
    *mut InlinedAllocation,
    __Cr_less_755af<*mut InlinedAllocation>,
    __Cr___tree_node_c55ed<*mut InlinedAllocation, *mut InlinedAllocation>,
>;

pub type ZoneSet_PropertyKey =
    ZoneSet<PropertyKey, __Cr_less_755af<PropertyKey>, __Cr___tree_node_c55ed<PropertyKey, PropertyKey>>;

pub type ZoneSet_ValueNode_ptr =
    ZoneSet<*mut ValueNode, __Cr_less_755af<*mut ValueNode>, __Cr___tree_node_c55ed<*mut ValueNode, *mut ValueNode>>;

impl rt::Destroy for ZoneSet_ValueNode_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet_ValueNode_ptr) { ZoneSet_ValueNode_ptr::internal_dtor_bd1c5(this) }
}

impl<K: Copy, Compare: Copy, T: Copy> ZoneSet<K, Compare, T> {
    /// Constructs an empty set.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        set::<K, Compare, ZoneAllocator<K>, __Cr___tree_07227<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>::__Cr_ctor_T_T_f3749(this as *mut set<K, Compare, ZoneAllocator<K>, __Cr___tree_07227<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>, rt::zeroed::<Compare>(), ZoneAllocator::<K>::new(zone));
    }
}

/// A wrapper subclass for std::multiset to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultiset_LiveRange_ptr_0067 {
    pub base: multiset_LiveRange_ptr_9b38,
}

impl ZoneMultiset_LiveRange_ptr_0067 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        multiset_LiveRange_ptr_9b38::__Cr_dtor_d38c6(this as *mut multiset_LiveRange_ptr_9b38);
    }

    /// Constructs an empty multiset.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        multiset_LiveRange_ptr_9b38::ctor_UnhandledLiveRangeOrdering_ref(
            this as *mut multiset_LiveRange_ptr_9b38,
            rt::zeroed!(LinearScanAllocator_UnhandledLiveRangeOrdering),
            ZoneAllocator::<*mut LiveRange>::new(zone),
        );
    }
}

/// A wrapper subclass for std::map to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneMap_b5bd3<K, V, Compare> {
    pub base: __Cr_map_70abd<K, V, Compare, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>,
    pub _of: std::marker::PhantomData<(K, V, Compare)>,
}

pub type ZoneMap_cf99 = internal_ZoneMap_b5bd3<
    *const AstRawString,
    *const SourceTextModuleDescriptor_Entry,
    __Cr_less_755af<*const AstRawString>,
>;

impl<K: Copy, V: Copy, Compare: Copy> rt::Destroy for internal_ZoneMap_b5bd3<K, V, Compare> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_ZoneMap_b5bd3<K, V, Compare>) {
        internal_ZoneMap_b5bd3::<K, V, Compare>::dtor(this)
    }
}

impl<K: Copy, V: Copy, Compare: Copy> internal_ZoneMap_b5bd3<K, V, Compare> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_map_70abd::<K, V, Compare, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>::__Cr_dtor_8ad13(
            this as *mut __Cr_map_70abd<K, V, Compare, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>,
        );
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        __Cr_map_70abd::<K, V, Compare, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>::ctor_T(
            this as *mut __Cr_map_70abd<K, V, Compare, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>,
            rt::zeroed::<Compare>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneMap_2290 = internal_ZoneMap_b5bd3<
    *const AstRawString,
    *const SourceTextModuleDescriptor_Entry,
    SourceTextModuleDescriptor_AstRawStringComparer,
>;

pub type ZoneMap_bdc7 = internal_ZoneMap_b5bd3<
    *const AstRawString,
    pair<*const AstRawString, Scanner_Location>,
    ImportAttributesKeyComparer,
>;

pub type ZoneMap_ccce = internal_ZoneMap_b5bd3<
    *const AstRawString,
    *mut SourceTextModuleDescriptor_Entry,
    SourceTextModuleDescriptor_AstRawStringComparer,
>;

pub type ZoneMap_f64_u32 = internal_ZoneMap_b5bd3<f64, u32, __Cr_less_755af<f64>>;

pub type ZoneMap_i32_OsrScopeState =
    internal_ZoneMap_b5bd3<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState, __Cr_less_755af<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneMap_10317<K, V> {
    pub base: __Cr_map_70abd<K, V, __Cr_less_755af<K>, __Cr___tree_node_51565<__value_type<K, V>, pair<K, V>>>,
    pub _of: std::marker::PhantomData<(K, V)>,
}

impl internal_ZoneMap_10317<i32, i32> {
    #[inline]
    pub unsafe fn ctor_ZoneMap_i32_i32_ref(this: *mut Self, p1: *mut Self) {
        map_i32_i32_less_i32_9142::ctor(this as *mut map_i32_i32_less_i32_9142, p1 as *mut map_i32_i32_less_i32_9142);
    }
}

impl<V: Copy> internal_ZoneMap_10317<i32, V> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>>>,
            __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>,
            __tree___tree_deleter<
                __value_type<i32, V>,
                __map_value_compare<i32, pair<i32, V>, __Cr_less_755af<i32>>,
                ZoneAllocator<pair<i32, V>>,
                ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>>,
            >,
            __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>,
        >: rt::Destroy,
    {
        __Cr_map_70abd::<i32, V, __Cr_less_755af<i32>, __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>>::__Cr_op_assign_T_66527(this as *mut __Cr_map_70abd<i32, V, __Cr_less_755af<i32>, __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>>, p1 as *const __Cr_map_70abd<i32, V, __Cr_less_755af<i32>, __Cr___tree_node_51565<__value_type<i32, V>, pair<i32, V>>>);
        this
    }
}

impl<K: Copy, V: Copy> internal_ZoneMap_10317<K, V> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_map_70abd::<K, V, __Cr_less_755af<K>, __Cr___tree_node_51565<__value_type<K, V>, pair<K, V>>>::__Cr_dtor_f60cb(this as *mut __Cr_map_70abd<K, V, __Cr_less_755af<K>, __Cr___tree_node_51565<__value_type<K, V>, pair<K, V>>>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        __Cr_map_70abd::<K, V, __Cr_less_755af<K>, __Cr___tree_node_51565<__value_type<K, V>, pair<K, V>>>::ctor_T(
            this as *mut __Cr_map_70abd<
                K,
                V,
                __Cr_less_755af<K>,
                __Cr___tree_node_51565<__value_type<K, V>, pair<K, V>>,
            >,
            rt::zeroed::<__Cr_less_755af<K>>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneMap_i32_e2e8 = internal_ZoneMap_b5bd3<i32, *mut ZoneMap_i32_BasicBlock_ptr, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_BasicBlock_ptr = internal_ZoneMap_b5bd3<i32, *mut BasicBlock, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_Environment_ptr =
    internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_InductionVariable_ptr = internal_ZoneMap_b5bd3<i32, *mut InductionVariable, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_9ed1 = internal_ZoneMap_b5bd3<
    i32,
    compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    __Cr_less_755af<i32>,
>;

impl<K: Copy, V: Copy> internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>> {
    #[inline]
    pub unsafe fn internal_op_assign_T_9f2df(this: *mut Self, p1: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>>,
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
            __tree___tree_deleter<
                __value_type<K, V>,
                __map_value_compare<K, pair<K, V>, __Cr_less_755af<K>>,
                ZoneAllocator<pair<K, V>>,
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>,
            >,
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
        >: rt::Destroy,
    {
        __Cr_map_70abd::<K, V, __Cr_less_755af<K>, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>::__Cr_op_assign_T_e9ce7(this as *mut __Cr_map_70abd<K, V, __Cr_less_755af<K>, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>, p1 as *const __Cr_map_70abd<K, V, __Cr_less_755af<K>, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_b7149(this: *mut Self, p1: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
            __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>>,
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
            __tree___tree_deleter<
                __value_type<K, V>,
                __map_value_compare<K, pair<K, V>, __Cr_less_755af<K>>,
                ZoneAllocator<pair<K, V>>,
                ZoneAllocator<__Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>,
            >,
            __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>,
        >: rt::Destroy,
    {
        __Cr_map_70abd::<K, V, __Cr_less_755af<K>, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>::__Cr_op_assign_T_f13d7(this as *mut __Cr_map_70abd<K, V, __Cr_less_755af<K>, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>, p1 as *const __Cr_map_70abd<K, V, __Cr_less_755af<K>, __Cr___tree_node_c55ed<__value_type<K, V>, pair<K, V>>>);
        this
    }
}

pub type ZoneMap_i32_PhiMapValue_ptr =
    internal_ZoneMap_b5bd3<i32, *mut RegisterAllocationData_PhiMapValue, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_ContextScopeInfo = internal_ZoneMap_b5bd3<i32, ContextScopeInfo, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_Int32Constant_ptr = internal_ZoneMap_b5bd3<i32, *mut Int32Constant, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_SmiConstant_ptr = internal_ZoneMap_b5bd3<i32, *mut SmiConstant, __Cr_less_755af<i32>>;

pub type ZoneMap_i32_TaggedIndexConstant_ptr =
    internal_ZoneMap_b5bd3<i32, *mut TaggedIndexConstant, __Cr_less_755af<i32>>;

pub type ZoneMap_isize_IntPtrConstant_ptr = internal_ZoneMap_b5bd3<isize, *mut IntPtrConstant, __Cr_less_755af<isize>>;

pub type ZoneMap_cee4 = internal_ZoneMap_b5bd3<pair<*mut Node, usize>, BranchCondition, less_pair_Node_ptr_usize>;

impl<V: Copy> internal_ZoneMap_b5bd3<pair<*mut Node, usize>, V, less_pair_Node_ptr_usize> {
    #[inline]
    pub unsafe fn internal_op_assign_T_d17ef(this: *mut Self, p1: *const Self) -> *mut Self
    where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
                >,
            >,
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
        >: rt::Destroy,
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
            __tree___tree_deleter<
                __value_type<pair<*mut Node, usize>, V>,
                __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, V>, less_pair_Node_ptr_usize>,
                ZoneAllocator<pair<pair<*mut Node, usize>, V>>,
                ZoneAllocator<
                    __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
                >,
            >,
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
        >: rt::Destroy,
    {
        __Cr_map_70abd::<
            pair<*mut Node, usize>,
            V,
            less_pair_Node_ptr_usize,
            __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
        >::__Cr_op_assign_T_f2467(
            this as *mut __Cr_map_70abd<
                pair<*mut Node, usize>,
                V,
                less_pair_Node_ptr_usize,
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
            >,
            p1 as *const __Cr_map_70abd<
                pair<*mut Node, usize>,
                V,
                less_pair_Node_ptr_usize,
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, V>, pair<pair<*mut Node, usize>, V>>,
            >,
        );
        this
    }
}

pub type ZoneMap_pair_Node_ptr_usize_NodeWithType =
    internal_ZoneMap_b5bd3<pair<*mut Node, usize>, NodeWithType, less_pair_Node_ptr_usize>;

pub type DelayedInsertionMap =
    internal_ZoneMap_b5bd3<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand, DelayedInsertionMapCompare>;

pub type ZoneMap_0ae1 =
    internal_ZoneMap_b5bd3<tuple_SlotKind_i32_const_void_ptr, i32, __Cr_less_755af<tuple_SlotKind_i32_const_void_ptr>>;

pub type ZoneMap_u32_Vector_InliningTree_ptr =
    internal_ZoneMap_b5bd3<u32, base_Vector_02473<*mut InliningTree>, __Cr_less_755af<u32>>;

pub type ZoneMap_u32_NodeObservation_ptr = internal_ZoneMap_b5bd3<u32, *mut NodeObservation, __Cr_less_755af<u32>>;

pub type ZoneMap_u32_00e1 = internal_ZoneMap_b5bd3<
    u32,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    __Cr_less_755af<u32>,
>;

pub type ZoneMap_u32_Uint32Constant_ptr = internal_ZoneMap_b5bd3<u32, *mut Uint32Constant, __Cr_less_755af<u32>>;

impl rt::Destroy for internal_ZoneMap_10317<u32, MovableLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_ZoneMap_10317<u32, MovableLabel>) {
        internal_ZoneMap_10317::<u32, MovableLabel>::dtor(this)
    }
}

pub type ZoneMap_usize_Float64Constant_ptr =
    internal_ZoneMap_b5bd3<usize, *mut Float64Constant, __Cr_less_755af<usize>>;

pub type ZoneMap_usize_HeapConstant_ptr = internal_ZoneMap_b5bd3<usize, *mut HeapConstant, __Cr_less_755af<usize>>;

pub type ZoneMap_usize_HoleyFloat64Constant_ptr =
    internal_ZoneMap_b5bd3<usize, *mut HoleyFloat64Constant, __Cr_less_755af<usize>>;

pub type CharacterClassStrings = internal_ZoneMap_b5bd3<base_Vector_d161b<u32>, *mut Tree, CharacterClassStringLess>;

pub type ZoneMap_RootIndex_RootConstant_ptr =
    internal_ZoneMap_b5bd3<RootIndex, *mut RootConstant, __Cr_less_755af<u16>>;

pub type ZoneMap_Tagged_Smi_u32 = internal_ZoneMap_b5bd3<Tagged_Smi, u32, __Cr_less_755af<Tagged_Smi>>;

pub type ZoneMap_ZoneObject_ptr_f517 =
    internal_ZoneMap_b5bd3<*mut ZoneObject, *mut AstNodeSourceRanges, __Cr_less_755af<*mut ZoneObject>>;

pub type ZoneMap_MoveKey_Dummy =
    internal_ZoneMap_b5bd3<MoveKey, MoveOptimizer_MigrateMoves_Dummy, __Cr_less_755af<MoveKey>>;

pub type ZoneMap_MoveKey_usize = internal_ZoneMap_b5bd3<MoveKey, usize, __Cr_less_755af<MoveKey>>;

pub type ZoneMap_BasicBlock_ptr_Node_ptr =
    internal_ZoneMap_b5bd3<*mut BasicBlock, *mut Node, __Cr_less_755af<*mut BasicBlock>>;

pub type ZoneMap_HeapObjectRef_HeapConstant_ptr =
    internal_ZoneMap_b5bd3<HeapObjectRef, *mut HeapConstant, __Cr_less_755af<HeapObjectRef>>;

pub type ZoneMap_HeapObjectRef_9652 =
    internal_ZoneMap_b5bd3<HeapObjectRef, *mut TrustedConstant, __Cr_less_755af<HeapObjectRef>>;

pub type ZoneMap_2d6a =
    internal_ZoneMap_b5bd3<*mut InstructionOperand, *mut UsePosition, __Cr_less_755af<*mut InstructionOperand>>;

pub type ZoneMap_a1d5 = internal_ZoneMap_b5bd3<InstructionOperand, i32, OperandAsKeyLess>;

pub type ZoneMap_a9e2 = internal_ZoneMap_b5bd3<InstructionOperand, *mut Assessment, OperandAsKeyLess>;

pub type ZoneMap_MapRef_ZoneVector_MapRef = internal_ZoneMap_b5bd3<MapRef, ZoneVector<MapRef>, __Cr_less_755af<MapRef>>;

pub type ZoneMap_Node_ptr_ZoneCompactSet_MapRef =
    internal_ZoneMap_b5bd3<*mut Node, ZoneCompactSet<MapRef>, __Cr_less_755af<*mut Node>>;

impl ZoneMap_Node_ptr_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn ctor_ZoneMap_Node_ptr_ZoneCompactSet_MapRef_ref(this: *mut Self, p1: *const Self) {
        map_Node_ptr_30b0::ctor_map_Node_ptr_30b0_ref(this as *mut map_Node_ptr_30b0, p1 as *const map_Node_ptr_30b0);
    }
}

pub type ZoneMap_Node_ptr_ZoneVector_Node_ptr =
    internal_ZoneMap_b5bd3<*mut Node, ZoneVector<*mut Node>, __Cr_less_755af<*mut Node>>;

pub type internal_ZoneMap_Node_ptr_FieldInfo_f41a2 =
    internal_ZoneMap_b5bd3<*mut Node, CsaLoadElimination_FieldInfo, __Cr_less_755af<*mut Node>>;

pub type internal_ZoneMap_Node_ptr_FieldInfo_80d7f =
    internal_ZoneMap_b5bd3<*mut Node, LoadElimination_FieldInfo, __Cr_less_755af<*mut Node>>;

impl internal_ZoneMap_Node_ptr_FieldInfo_80d7f {
    #[inline]
    pub unsafe fn ctor_ZoneMap_Node_ptr_FieldInfo_ref(this: *mut Self, p1: *const Self) {
        map_Node_ptr_06b6::ctor_map_Node_ptr_06b6_ref(this as *mut map_Node_ptr_06b6, p1 as *const map_Node_ptr_06b6);
    }
}

pub type ZoneMap_Node_ptr_862a = internal_ZoneMap_b5bd3<
    *mut Node,
    compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    __Cr_less_755af<*mut Node>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMap_Node_ptr_f31d {
    pub base: map_Node_ptr_33f9,
}

pub type ZoneMap_Node_ptr_FieldOrElementValue =
    internal_ZoneMap_b5bd3<*mut Node, WasmLoadElimination_FieldOrElementValue, __Cr_less_755af<*mut Node>>;

pub type ZoneMap_RpoNumber_BlockAssessments_ptr =
    internal_ZoneMap_b5bd3<RpoNumber, *mut BlockAssessments, __Cr_less_755af<RpoNumber>>;

pub type ZoneMap_RpoNumber_DelayedAssessments_ptr =
    internal_ZoneMap_b5bd3<RpoNumber, *mut RegisterAllocatorVerifier_DelayedAssessments, __Cr_less_755af<RpoNumber>>;

pub type ZoneMap_TopLevelLiveRange_ptr_Dummy = internal_ZoneMap_b5bd3<
    *mut TopLevelLiveRange,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    __Cr_less_755af<*mut TopLevelLiveRange>,
>;

pub type ZoneMap_f56d = internal_ZoneMap_b5bd3<
    *mut TopLevelLiveRange,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
>;

pub type ZoneMap_TopLevelLiveRange_ptr_i32 =
    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, i32, __Cr_less_755af<*mut TopLevelLiveRange>>;

pub type ZoneMap_33f4 =
    internal_ZoneMap_b5bd3<*mut TopLevelLiveRange, *mut AllocatedOperand, __Cr_less_755af<*mut TopLevelLiveRange>>;

pub type ZoneMap_Variable_Node_ptr = internal_ZoneMap_b5bd3<Variable, *mut Node, __Cr_less_755af<Variable>>;

pub type ZoneMap_OpIndex_usize = internal_ZoneMap_b5bd3<OpIndex, usize, __Cr_less_755af<OpIndex>>;

pub type ZoneMap_c792 = internal_ZoneMap_b5bd3<
    *mut InlinedAllocation,
    SmallZoneVector_InlinedAllocation_ptr_2,
    __Cr_less_755af<*mut InlinedAllocation>,
>;

pub type ZoneMap_ValueNode_ptr_BoundsCheckInfo = internal_ZoneMap_b5bd3<
    *mut ValueNode,
    BoundsCheckEliminationProcessor_BoundsCheckInfo,
    __Cr_less_755af<*mut ValueNode>,
>;

impl ZoneMap_ValueNode_ptr_BoundsCheckInfo {
    #[inline]
    pub unsafe fn ctor_ZoneMap_ValueNode_ptr_BoundsCheckInfo_ref(this: *mut Self, p1: *mut Self) {
        map_ValueNode_ptr_6f3b::ctor(this as *mut map_ValueNode_ptr_6f3b, p1 as *mut map_ValueNode_ptr_6f3b);
    }
}

pub type ZoneMap_ValueNode_ptr_Range = internal_ZoneMap_b5bd3<*mut ValueNode, Range, __Cr_less_755af<*mut ValueNode>>;

pub type ZoneMap_Capture_ptr_3e9d =
    internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<u8, 0>>;

pub type ZoneMap_Capture_ptr_3aa5 =
    internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<u8, 1>>;

pub type ZoneMap_Capture_ptr_8bf2 =
    internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<u16, 0>>;

pub type ZoneMap_Capture_ptr_4bbf =
    internal_ZoneMap_b5bd3<*mut Capture, *mut ZoneList<i32>, ParserImpl_CaptureNameLess<u16, 1>>;

/// A wrapper subclass for std::unordered_map to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedMap<K, V, Hash, KeyEqual> {
    pub base: __Cr_unordered_map_7b685<K, V, Hash, KeyEqual>,
    pub _of: std::marker::PhantomData<(K, V, Hash, KeyEqual)>,
}

pub type ZoneUnorderedMap_const_Block_ptr_IterationCount =
    ZoneUnorderedMap<*const Block, IterationCount, hash<*const Block>, __Cr_equal_to_7c429<*const Block>>;

impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn internal_dtor_01029(this: *mut Self) {
        __Cr_unordered_map_7b685::<K, V, Hash, KeyEqual>::__Cr_dtor_c6833(
            this as *mut __Cr_unordered_map_7b685<K, V, Hash, KeyEqual>,
        );
    }

    #[inline]
    pub unsafe fn internal_dtor_9126b(this: *mut Self) {
        __Cr_unordered_map_7b685::<K, V, Hash, KeyEqual>::__Cr_dtor_77b65(
            this as *mut __Cr_unordered_map_7b685<K, V, Hash, KeyEqual>,
        );
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn ctor_Zone_ptr(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        __Cr_unordered_map_7b685::<K, V, Hash, KeyEqual>::ctor_usize(
            this as *mut __Cr_unordered_map_7b685<K, V, Hash, KeyEqual>,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneUnorderedMap_const_Block_ptr_LoopInfo =
    ZoneUnorderedMap<*const Block, LoopFinder_LoopInfo, hash<*const Block>, __Cr_equal_to_7c429<*const Block>>;

pub type ZoneUnorderedMap_const_LoadOp_ptr_f9fd = ZoneUnorderedMap<
    *const LoadOp,
    *const Simd128ReplaceLaneOp,
    hash<*const LoadOp>,
    __Cr_equal_to_7c429<*const LoadOp>,
>;

pub type ZoneUnorderedMap_909e = ZoneUnorderedMap<
    *const Simd128ReplaceLaneOp,
    OpIndex,
    hash<*const Simd128ReplaceLaneOp>,
    __Cr_equal_to_7c429<*const Simd128ReplaceLaneOp>,
>;

pub type ZoneUnorderedMap_const_BasicBlock_ptr_Block_ptr = ZoneUnorderedMap<
    *const crate::src::maglev::maglev_basic_block::BasicBlock,
    *mut Block,
    hash<*const crate::src::maglev::maglev_basic_block::BasicBlock>,
    __Cr_equal_to_7c429<*const crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

pub type ZoneUnorderedMap_const_NodeBase_ptr_OpIndex =
    ZoneUnorderedMap<*const NodeBase, OpIndex, hash<*const NodeBase>, __Cr_equal_to_7c429<*const NodeBase>>;

pub type ZoneUnorderedMap_i32_a6c2 = ZoneUnorderedMap<
    i32,
    DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>,
    hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

pub type ConstantMap = ZoneUnorderedMap<i32, Constant, hash<i32>, __Cr_equal_to_7c429<i32>>;

pub type ZoneUnorderedMap_i32_ScheduleGraphNode_ptr =
    ZoneUnorderedMap<i32, *mut InstructionScheduler_ScheduleGraphNode, hash<i32>, __Cr_equal_to_7c429<i32>>;

pub type ZoneUnorderedMap_i32_Node_ptr = ZoneUnorderedMap<i32, *mut Node, hash<i32>, __Cr_equal_to_7c429<i32>>;

pub type ZoneUnorderedMap_i32_b2e1 =
    ZoneUnorderedMap<i32, SnapshotTableKey_const_ValueNode_ptr_NoKeyData, hash<i32>, __Cr_equal_to_7c429<i32>>;

pub type ZoneUnorderedMap_i32_Variable = ZoneUnorderedMap<
    i32,
    SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
    hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

pub type ZoneUnorderedMap_isize_Node_ptr = ZoneUnorderedMap<isize, *mut Node, hash<isize>, __Cr_equal_to_7c429<isize>>;

pub type ZoneUnorderedMap_pair_i32_i8_Node_ptr =
    ZoneUnorderedMap<pair<i32, i8>, *mut Node, hash_pair_i32_i8, equal_to_pair_i32_i8>;

pub type ZoneUnorderedMap_pair_isize_i8_Node_ptr =
    ZoneUnorderedMap<pair<isize, i8>, *mut Node, hash_pair_isize_i8, equal_to_pair_isize_i8>;

pub type ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr = ZoneUnorderedMap<
    tuple_ValueNode_ptr_i32,
    *mut crate::src::maglev::maglev_ir::Node,
    hash<tuple_ValueNode_ptr_i32>,
    __Cr_equal_to_7c429<tuple_ValueNode_ptr_i32>,
>;

impl ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_ptr {
    #[inline]
    pub unsafe fn internal_ctor_ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_p_827b4(
        this: *mut Self,
        p1: *const Self,
    ) {
        unordered_map_c5d1::__Cr_ctor_unordered_map_c5d1_ref_533b7(
            this as *mut unordered_map_c5d1,
            p1 as *const unordered_map_c5d1,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ZoneUnorderedMap_tuple_ValueNode_ptr_i32_Node_p_99d15(this: *mut Self, p1: *mut Self) {
        unordered_map_c5d1::__Cr_ctor_unordered_map_c5d1_ref_68049(
            this as *mut unordered_map_c5d1,
            p1 as *mut unordered_map_c5d1,
        );
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        unordered_map_c5d1::op_assign(this as *mut unordered_map_c5d1, p1 as *const unordered_map_c5d1);
        this
    }
}

pub type ZoneUnorderedMap_u32_i32 = ZoneUnorderedMap<u32, i32, hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type ZoneUnorderedMap_u32_Handle_FixedUInt16Array =
    ZoneUnorderedMap<u32, Handle_FixedUInt16Array, hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr =
    ZoneUnorderedMap<u32, *mut ZoneList<CharacterRange>, hash<u32>, __Cr_equal_to_7c429<u32>>;

impl rt::Destroy for ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr) {
        ZoneUnorderedMap_u32_ZoneList_CharacterRange_ptr::internal_dtor_01029(this)
    }
}

pub type ZoneUnorderedMap_u32_State = ZoneUnorderedMap<u32, VariableTracker_State, hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type ZoneUnorderedMap_u32_VirtualObject_ptr =
    ZoneUnorderedMap<u32, *mut VirtualObject, hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type ZoneUnorderedMap_FunctionSig_ModuleTypeIndex = ZoneUnorderedMap<
    Signature<ValueType>,
    ModuleTypeIndex,
    hash<Signature<ValueType>>,
    __Cr_equal_to_7c429<Signature<ValueType>>,
>;

pub type ZoneUnorderedMap_FeedbackSource_7de8 =
    ZoneUnorderedMap<FeedbackSource, *const ProcessedFeedback, FeedbackSource_Hash, FeedbackSource_Equal>;

pub type ZoneUnorderedMap_FrameStateInput_f2c2 = ZoneUnorderedMap<
    InstructionSelector_FrameStateInput,
    *mut InstructionSelector_CachedStateValues,
    InstructionSelector_FrameStateInput_Hash,
    InstructionSelector_FrameStateInput_Equal,
>;

pub type ZoneUnorderedMap_Node_ptr_bool =
    ZoneUnorderedMap<*mut Node, bool, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

pub type ZoneUnorderedMap_Node_ptr_i32 =
    ZoneUnorderedMap<*mut Node, i32, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

pub type ZoneUnorderedMap_Node_ptr_ZoneVector_Node_ptr =
    ZoneUnorderedMap<*mut Node, ZoneVector<*mut Node>, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

pub type ZoneUnorderedMap_0fd0 =
    ZoneUnorderedMap<PropertyAccessTarget, PropertyAccessInfo, PropertyAccessTarget_Hash, PropertyAccessTarget_Equal>;

pub type ZoneUnorderedMap_RpoNumber_6b85 = ZoneUnorderedMap<
    RpoNumber,
    ZoneVector<GapJumpRecord_Record>,
    GapJumpRecord_RpoNumberHash,
    __Cr_equal_to_7c429<RpoNumber>,
>;

pub type ZoneUnorderedMap_OpIndex_ZoneVector_PackNode_ptr =
    ZoneUnorderedMap<OpIndex, ZoneVector<*mut PackNode>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

pub type ZoneUnorderedMap_OpIndex_6831 =
    ZoneUnorderedMap<OpIndex, ZoneVector<*mut ShufflePackNode>, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

pub type ZoneUnorderedMap_OpIndex_PackNode_ptr =
    ZoneUnorderedMap<OpIndex, *mut PackNode, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

pub type ZoneUnorderedMap_OpIndex_BaseData =
    ZoneUnorderedMap<OpIndex, BaseData, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

pub type ZoneUnorderedMap_OpIndex_ValueType =
    ZoneUnorderedMap<OpIndex, ValueType, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

pub type ZoneUnorderedMap_4b2b = ZoneUnorderedMap<
    WasmMemoryAddress,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    hash<WasmMemoryAddress>,
    __Cr_equal_to_7c429<WasmMemoryAddress>,
>;

pub type ZoneUnorderedMap_3e96 = ZoneUnorderedMap<
    *mut InlinedAllocation,
    *mut ZoneUnorderedSet_InlinedAllocation_ptr,
    hash<*mut InlinedAllocation>,
    __Cr_equal_to_7c429<*mut InlinedAllocation>,
>;

/// A wrapper subclass for std::unordered_set to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedSet<K, Hash, KeyEqual> {
    pub base: unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, __Cr___hash_table_51e7d<K, Hash, KeyEqual, K>>,
    pub _of: std::marker::PhantomData<(K, Hash, KeyEqual)>,
}

pub type ZoneUnorderedSet_12a3 = ZoneUnorderedSet<
    *const CompilationDependency,
    CompilationDependencies_CompilationDependencyHash,
    CompilationDependencies_CompilationDependencyEqual,
>;

impl<K: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedSet<K, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set::<K, Hash, KeyEqual, ZoneAllocator<K>, __Cr___hash_table_51e7d<K, Hash, KeyEqual, K>>::__Cr_dtor_6ff7b(this as *mut unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, __Cr___hash_table_51e7d<K, Hash, KeyEqual, K>>);
    }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        unordered_set::<K, Hash, KeyEqual, ZoneAllocator<K>, __Cr___hash_table_51e7d<K, Hash, KeyEqual, K>>::ctor_usize_T_T_T(this as *mut unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, __Cr___hash_table_51e7d<K, Hash, KeyEqual, K>>, bucket_count, &rt::zeroed::<Hash>(), &rt::zeroed::<KeyEqual>(), &ZoneAllocator::<K>::new(zone));
    }
}

pub type ZoneUnorderedSet_const_Operation_ptr =
    ZoneUnorderedSet<*const Operation, hash<*const Operation>, __Cr_equal_to_7c429<*const Operation>>;

pub type ZoneUnorderedSet_Handle_String__hash_equal_to =
    ZoneUnorderedSet<Handle<String_>, Handle_hash<String_>, Handle_equal_to<String_>>;

pub type ZoneUnorderedSet_Tagged_SourceTextModule_Hash = ZoneUnorderedSet<
    internal_Tagged_c3d49<SourceTextModule, Tagged_HeapObject>,
    Module_Hash,
    equal_to_Tagged_SourceTextModule,
>;

impl<K: Copy, Hash: Copy> rt::Destroy for ZoneUnorderedSet<K, Hash, __Cr_equal_to_7c429<K>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedSet<K, Hash, __Cr_equal_to_7c429<K>>) {
        ZoneUnorderedSet::<K, Hash, __Cr_equal_to_7c429<K>>::dtor(this)
    }
}

pub type ZoneUnorderedSet_Node_ptr = ZoneUnorderedSet<*mut Node, hash<*mut Node>, __Cr_equal_to_7c429<*mut Node>>;

pub type ZoneUnorderedSet_Node_ptr_NodeHashCode_NodeEquals =
    ZoneUnorderedSet<*mut Node, NodeHashCache_NodeHashCode, NodeHashCache_NodeEquals>;

pub type ZoneUnorderedSet_OpIndex = ZoneUnorderedSet<OpIndex, hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

pub type ZoneUnorderedSet_InlinedAllocation_ptr =
    ZoneUnorderedSet<*mut InlinedAllocation, hash<*mut InlinedAllocation>, __Cr_equal_to_7c429<*mut InlinedAllocation>>;

/// A wrapper subclass for std::multimap to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultimap_eec4 {
    pub base: multimap_c7b2,
}

impl ZoneMultimap_eec4 {
    /// Constructs an empty multimap.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        multimap_c7b2::ctor_AstRawStringComparer_ref(
            this as *mut multimap_c7b2,
            rt::zeroed!(SourceTextModuleDescriptor_AstRawStringComparer),
            ZoneAllocator_523c::new(zone),
        );
    }
}

/// A wrapper subclass for base::SmallVector to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallZoneVector<T, const kSize: usize, const N: usize> {
    pub base: base_SmallVector_cb3a9<T, kSize, N>,
}

pub type SmallZoneVector_RangeUseCount_16 =
    SmallZoneVector<LinearScanAllocator_ChooseOneOfTwoPredecessorStates_RangeUseCount, 16, 256>;

pub type SmallZoneVector_bool_32 = SmallZoneVector<bool, 32, 32>;

pub type SmallZoneVector_const_Simd128ShuffleOp_ptr_8 = SmallZoneVector<*const Simd128ShuffleOp, 8, 64>;

pub type SmallZoneVector_pair_ValueNode_ptr_Field_8 = SmallZoneVector<pair<*mut ValueNode, Field>, 8, 192>;

pub type SmallZoneVector_tuple_ValueNode_ptr_i32_8 = SmallZoneVector<tuple_ValueNode_ptr_i32, 8, 128>;

impl SmallZoneVector_tuple_ValueNode_ptr_i32_8 {
    #[inline]
    pub unsafe fn ctor_SmallZoneVector_tuple_ValueNode_ptr_i32_8_ref(this: *mut Self, p1: *mut Self) {
        SmallVector_8e18::ctor_SmallVector_8e18_ref(this as *mut SmallVector_8e18, p1 as *mut SmallVector_8e18);
    }
}

pub type SmallZoneVector_ExportClauseData_8 = SmallZoneVector<Parser_ExportClauseData, 8, 192>;

pub type SmallZoneVector_Instruction_ptr_8 = SmallZoneVector<*mut Instruction, 8, 64>;

pub type SmallZoneVector_MapRef_2 = SmallZoneVector<MapRef, 2, 16>;

pub type SmallZoneVector_MapRef_4 = SmallZoneVector<MapRef, 4, 32>;

pub type SmallZoneVector_MapRef_8 = SmallZoneVector<MapRef, 8, 64>;

pub type SmallZoneVector_Block_ptr_16 = SmallZoneVector<*mut Block, 16, 128>;

pub type SmallZoneVector_OpIndex_16 = SmallZoneVector<OpIndex, 16, 64>;

pub type SmallZoneVector_OpIndex_4 = SmallZoneVector<OpIndex, 4, 16>;

pub type SmallZoneVector_ShuffleWindow_8 = SmallZoneVector<WasmShuffleAnalyzer_ShuffleWindow, 8, 128>;

impl SmallZoneVector_ShuffleWindow_8 {
    #[inline]
    pub unsafe fn ctor_SmallZoneVector_ShuffleWindow_8_ref(this: *mut Self, p1: *const Self) {
        SmallVector_ShuffleWindow_8_c37c::ctor_SmallVector_ShuffleWindow_8_c37c_ref(
            this as *mut SmallVector_ShuffleWindow_8_c37c,
            p1 as *const SmallVector_ShuffleWindow_8_c37c,
        );
    }
}

pub type SmallZoneVector_BasicBlock_ptr_32 =
    SmallZoneVector<*mut crate::src::maglev::maglev_basic_block::BasicBlock, 32, 256>;

pub type SmallZoneVector_InlinedAllocation_ptr_2 = SmallZoneVector<*mut InlinedAllocation, 2, 16>;

pub type SmallZoneVector_Tree_ptr_8 = SmallZoneVector<*mut Tree, 8, 64>;

pub type SmallZoneVector_Value_16 = SmallZoneVector<Value, 16, 128>;

pub type SmallZoneVector_Value_4 = SmallZoneVector<Value, 4, 32>;

pub type SmallZoneVector_LiftoffVarState_16 = SmallZoneVector<LiftoffVarState, 16, 192>;

impl SmallZoneVector_LiftoffVarState_16 {
    #[inline]
    pub unsafe fn ctor_SmallZoneVector_LiftoffVarState_16_ref(this: *mut Self, p1: *mut Self) {
        SmallVector_LiftoffVarState_be21::ctor_SmallVector_LiftoffVarState_be21_ref(
            this as *mut SmallVector_LiftoffVarState_be21,
            p1 as *mut SmallVector_LiftoffVarState_be21,
        );
    }

    #[inline]
    pub unsafe fn internal_op_assign_SmallZoneVector_LiftoffVarState_16_ref_1490c(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        SmallVector_LiftoffVarState_be21::base_op_assign_SmallVector_LiftoffVarState_be21_ref_81a27(
            this as *mut SmallVector_LiftoffVarState_be21,
            p1 as *const SmallVector_LiftoffVarState_be21,
        );
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_SmallZoneVector_LiftoffVarState_16_ref_09199(
        this: *mut Self,
        p1: *mut Self,
    ) -> *mut Self {
        SmallVector_LiftoffVarState_be21::base_op_assign_SmallVector_LiftoffVarState_be21_ref_ffe73(
            this as *mut SmallVector_LiftoffVarState_be21,
            p1 as *mut SmallVector_LiftoffVarState_be21,
        );
        this
    }
}

impl<T: Copy, const kSize: usize, const N: usize> SmallZoneVector<T, kSize, N> {
    /// Constructs an empty small vector.
    #[inline]
    pub unsafe fn ctor<const M: usize>(this: *mut Self, zone: *mut Zone) {
        base_SmallVector_cb3a9::<T, kSize, N>::ctor::<M>(
            this as *mut base_SmallVector_cb3a9<T, kSize, N>,
            ZoneAllocator::<T>::new(zone),
        );
    }
}

impl SmallZoneVector_bool_32 {
    #[inline]
    pub unsafe fn internal_ctor_usize_Zone_ptr_71659(this: *mut Self, size: usize, zone: *mut Zone) {
        SmallVector_bool_32_ZoneBoolAllocator::ctor_usize_ZoneBoolAllocator_ref(
            this as *mut SmallVector_bool_32_ZoneBoolAllocator,
            size,
            ZoneAllocator::<bool>::new(zone),
        );
    }
}

impl SmallZoneVector_OpIndex_16 {
    #[inline]
    pub unsafe fn internal_ctor_usize_Zone_ptr_634a8(this: *mut Self, size: usize, zone: *mut Zone) {
        SmallVector_OpIndex_16_ZoneAllocator_OpIndex::ctor_usize_ZoneAllocator_OpIndex_ref(
            this as *mut SmallVector_OpIndex_16_ZoneAllocator_OpIndex,
            size,
            ZoneAllocator::<OpIndex>::new(zone),
        );
    }
}

/// Used by SmallZoneMap below. Essentially a closure around placement-new of
/// the "full" fallback ZoneMap. Called once SmallMap grows beyond kArraySize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapInit<ZoneMap> {
    pub zone_: *mut Zone,
    pub _of: std::marker::PhantomData<ZoneMap>,
}

impl<T: Copy, U: Copy, V: Copy> ZoneMapInit<internal_ZoneMap_b5bd3<T, U, V>> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone_: zone, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(self, map: *mut internal_ZoneMap_b5bd3<T, U, V>) {
        internal_ZoneMap_b5bd3::<T, U, V>::ctor(map, self.zone_);
    }
}

/// A wrapper subclass for base::SmallMap to make it easy to construct one that
/// uses a zone-allocated std::map as the fallback once the SmallMap outgrows
/// its inline storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallZoneMap<K, V, Compare, T> {
    pub base: T,
    pub _of: std::marker::PhantomData<(K, V, Compare)>,
}

pub type SmallZoneMap_MoveKey_Dummy_16 =
    SmallZoneMap<MoveKey, MoveOptimizer_MigrateMoves_Dummy, __Cr_less_755af<MoveKey>, SmallMap_c691>;

impl rt::Destroy for SmallZoneMap_MoveKey_Dummy_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap_MoveKey_Dummy_16) {
        SmallZoneMap_MoveKey_Dummy_16::internal_dtor_cb671(this)
    }
}

impl<K: Copy, V: Copy, const N: usize>
    SmallZoneMap<
        K,
        V,
        __Cr_less_755af<K>,
        base_SmallMap_c3a61<
            internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>,
            16,
            __Cr_equal_to_7c429<K>,
            ZoneMapInit<internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>>,
            N,
            K,
            V,
        >,
    >
{
    #[inline]
    pub unsafe fn internal_dtor_cb671(this: *mut Self) {
        base_SmallMap_c3a61::<
            internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>,
            16,
            __Cr_equal_to_7c429<K>,
            ZoneMapInit<internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>>,
            N,
            K,
            V,
        >::base_dtor_9489d(
            this as *mut base_SmallMap_c3a61<
                internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>,
                16,
                __Cr_equal_to_7c429<K>,
                ZoneMapInit<internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>>,
                N,
                K,
                V,
            >,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_b8ca5(this: *mut Self, zone: *mut Zone) {
        base_SmallMap_c3a61::<
            internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>,
            16,
            __Cr_equal_to_7c429<K>,
            ZoneMapInit<internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>>,
            N,
            K,
            V,
        >::ctor_T(
            this as *mut base_SmallMap_c3a61<
                internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>,
                16,
                __Cr_equal_to_7c429<K>,
                ZoneMapInit<internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>>,
                N,
                K,
                V,
            >,
            ZoneMapInit::<internal_ZoneMap_b5bd3<K, V, __Cr_less_755af<K>>>::new(zone),
        );
    }
}

pub type SmallZoneMap_MoveKey_usize_16 = SmallZoneMap<MoveKey, usize, __Cr_less_755af<MoveKey>, SmallMap_efe5>;

impl rt::Destroy for SmallZoneMap_MoveKey_usize_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap_MoveKey_usize_16) {
        SmallZoneMap_MoveKey_usize_16::internal_dtor_79aff(this)
    }
}

impl<K: Copy, V: Copy, Compare: Copy>
    SmallZoneMap<
        K,
        V,
        Compare,
        base_SmallMap_8e927<
            internal_ZoneMap_b5bd3<K, V, Compare>,
            16,
            __Cr_equal_to_7c429<K>,
            ZoneMapInit<internal_ZoneMap_b5bd3<K, V, Compare>>,
            K,
            V,
        >,
    >
{
    #[inline]
    pub unsafe fn internal_dtor_79aff(this: *mut Self) {
        base_SmallMap_8e927::<
            internal_ZoneMap_b5bd3<K, V, Compare>,
            16,
            __Cr_equal_to_7c429<K>,
            ZoneMapInit<internal_ZoneMap_b5bd3<K, V, Compare>>,
            K,
            V,
        >::base_dtor_adf25(
            this as *mut base_SmallMap_8e927<
                internal_ZoneMap_b5bd3<K, V, Compare>,
                16,
                __Cr_equal_to_7c429<K>,
                ZoneMapInit<internal_ZoneMap_b5bd3<K, V, Compare>>,
                K,
                V,
            >,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_58df7(this: *mut Self, zone: *mut Zone) {
        base_SmallMap_8e927::<
            internal_ZoneMap_b5bd3<K, V, Compare>,
            16,
            __Cr_equal_to_7c429<K>,
            ZoneMapInit<internal_ZoneMap_b5bd3<K, V, Compare>>,
            K,
            V,
        >::ctor_T(
            this as *mut base_SmallMap_8e927<
                internal_ZoneMap_b5bd3<K, V, Compare>,
                16,
                __Cr_equal_to_7c429<K>,
                ZoneMapInit<internal_ZoneMap_b5bd3<K, V, Compare>>,
                K,
                V,
            >,
            ZoneMapInit::<internal_ZoneMap_b5bd3<K, V, Compare>>::new(zone),
        );
    }
}

pub type SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16 = SmallZoneMap<
    *mut TopLevelLiveRange,
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    __Cr_less_755af<*mut TopLevelLiveRange>,
    SmallMap_aef9,
>;

impl rt::Destroy for SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16) {
        SmallZoneMap_TopLevelLiveRange_ptr_Dummy_16::internal_dtor_cb671(this)
    }
}

pub type SmallZoneMap_5481 = SmallZoneMap<
    *mut TopLevelLiveRange,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote,
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    SmallMap_b8ea,
>;

impl rt::Destroy for SmallZoneMap_5481 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap_5481) { SmallZoneMap_5481::internal_dtor_79aff(this) }
}

pub type SmallZoneMap_TopLevelLiveRange_ptr_i32_16 =
    SmallZoneMap<*mut TopLevelLiveRange, i32, __Cr_less_755af<*mut TopLevelLiveRange>, SmallMap_4241>;

impl rt::Destroy for SmallZoneMap_TopLevelLiveRange_ptr_i32_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap_TopLevelLiveRange_ptr_i32_16) {
        SmallZoneMap_TopLevelLiveRange_ptr_i32_16::internal_dtor_cb671(this)
    }
}

/// A wrapper subclass for absl::flat_hash_map to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAbslFlatHashMap<K, V, Hash, KeyEqual> {
    pub base: flat_hash_map<
        K,
        V,
        Hash,
        KeyEqual,
        ZoneAllocator<pair<K, V>>,
        container_internal_raw_hash_map_064a1<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
    >,
    pub _of: std::marker::PhantomData<(K, V, Hash, KeyEqual)>,
}

pub type ZoneAbslFlatHashMap_1a57 =
    ZoneAbslFlatHashMap<*const AstRawString, i32, HashEq_Hash<*const AstRawString>, HashEq_Eq<*const AstRawString>>;

impl rt::Destroy for ZoneAbslFlatHashMap_1a57 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashMap_1a57) { ZoneAbslFlatHashMap_1a57::internal_dtor_26ccc(this) }
}

impl ZoneAbslFlatHashMap_1a57 {
    #[inline]
    pub unsafe fn internal_dtor_26ccc(this: *mut Self) {
        flat_hash_map_b442::absl_dtor_0b76c(this as *mut flat_hash_map_b442);
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_f69ab(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_b442::ctor_ZoneAllocator_pair_const_AstRawString_ptr_i32_ref(
            this as *mut flat_hash_map_b442,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*const AstRawString>),
            rt::zeroed!(HashEq_Eq<*const AstRawString>),
            ZoneAllocator_pair_const_AstRawString_ptr_i32::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_ae9c = ZoneAbslFlatHashMap<
    *const Instruction,
    SourcePosition,
    HashEq_Hash<*const Instruction>,
    HashEq_Eq<*const Instruction>,
>;

pub type ZoneAbslFlatHashMap_3b1c = ZoneAbslFlatHashMap<
    *const AllocateOp,
    *const AllocateOp,
    HashEq_Hash<*const AllocateOp>,
    HashEq_Eq<*const AllocateOp>,
>;

impl ZoneAbslFlatHashMap_3b1c {
    #[inline]
    pub unsafe fn internal_dtor_34a6d(this: *mut Self) {
        flat_hash_map_229e::absl_dtor_d5435(this as *mut flat_hash_map_229e);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_ce547(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_229e::ctor_ZoneAllocator_6e76_ref(
            this as *mut flat_hash_map_229e,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*const AllocateOp>),
            rt::zeroed!(HashEq_Eq<*const AllocateOp>),
            ZoneAllocator_6e76::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq =
    ZoneAbslFlatHashMap<*const AllocateOp, u32, HashEq_Hash<*const AllocateOp>, HashEq_Eq<*const AllocateOp>>;

impl ZoneAbslFlatHashMap_const_AllocateOp_ptr_u32_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_ac0a6(this: *mut Self) {
        flat_hash_map_632d::absl_dtor_b0644(this as *mut flat_hash_map_632d);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_93a28(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_632d::ctor_ZoneAllocator_pair_const_AllocateOp_ptr_u32_ref(
            this as *mut flat_hash_map_632d,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*const AllocateOp>),
            rt::zeroed!(HashEq_Eq<*const AllocateOp>),
            ZoneAllocator_pair_const_AllocateOp_ptr_u32::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_43e4 = ZoneAbslFlatHashMap<
    *const crate::src::maglev::maglev_basic_block::BasicBlock,
    *const crate::src::maglev::maglev_basic_block::BasicBlock,
    HashEq_Hash<*const crate::src::maglev::maglev_basic_block::BasicBlock>,
    HashEq_Eq<*const crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

impl ZoneAbslFlatHashMap_43e4 {
    #[inline]
    pub unsafe fn internal_dtor_7684b(this: *mut Self) {
        flat_hash_map_c592::absl_dtor_d6347(this as *mut flat_hash_map_c592);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_84702(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_c592::ctor_ZoneAllocator_4cc7_ref(
            this as *mut flat_hash_map_c592,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*const crate::src::maglev::maglev_basic_block::BasicBlock>),
            rt::zeroed!(HashEq_Eq<*const crate::src::maglev::maglev_basic_block::BasicBlock>),
            ZoneAllocator_4cc7::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_i32_7138 = ZoneAbslFlatHashMap<
    i32,
    DoublyThreadedList<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
        crate::src::compiler::turboshaft::late_load_elimination_reducer::OffsetListTraits,
    >,
    Hash<i32>,
    __Cr_equal_to_7c429<i32>,
>;

impl ZoneAbslFlatHashMap_i32_7138 {
    #[inline]
    pub unsafe fn internal_dtor_33c20(this: *mut Self) {
        flat_hash_map_i32_e38b::absl_dtor_d27dc(this as *mut flat_hash_map_i32_e38b);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_ba7a5(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_i32_e38b::ctor_Hash_i32_ref(
            this as *mut flat_hash_map_i32_e38b,
            bucket_count,
            rt::zeroed!(Hash<i32>),
            rt::zeroed!(__Cr_equal_to_7c429<i32>),
            ZoneAllocator::<pair_const_i32_9ae8>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_pair_OpIndex_i32_a1a7 =
    ZoneAbslFlatHashMap<pair<OpIndex, i32>, SnapshotTableKey_0019, Hash_pair_OpIndex_i32, equal_to_pair_OpIndex_i32>;

impl ZoneAbslFlatHashMap_pair_OpIndex_i32_a1a7 {
    #[inline]
    pub unsafe fn internal_dtor_1916a(this: *mut Self) {
        flat_hash_map_pair_OpIndex_i32_3535::absl_dtor_ddf57(this as *mut flat_hash_map_pair_OpIndex_i32_3535);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_b0273(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_pair_OpIndex_i32_3535::ctor_Hash_pair_OpIndex_i32_ref(
            this as *mut flat_hash_map_pair_OpIndex_i32_3535,
            bucket_count,
            rt::zeroed!(Hash_pair_OpIndex_i32),
            rt::zeroed!(equal_to_pair_OpIndex_i32),
            ZoneAllocator::<pair_1028>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32 =
    ZoneAbslFlatHashMap<u32, u32, Hash<u32>, __Cr_equal_to_7c429<u32>>;

impl ZoneAbslFlatHashMap_u32_u32_Hash_u32_equal_to_u32 {
    #[inline]
    pub unsafe fn internal_dtor_c4253(this: *mut Self) {
        flat_hash_map_u32_u32_Hash_u32_a691::absl_dtor_9b38c(this as *mut flat_hash_map_u32_u32_Hash_u32_a691);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_6c854(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_u32_u32_Hash_u32_a691::ctor_Hash_u32_ref(
            this as *mut flat_hash_map_u32_u32_Hash_u32_a691,
            bucket_count,
            rt::zeroed!(Hash<u32>),
            rt::zeroed!(__Cr_equal_to_7c429<u32>),
            ZoneAllocator_pair_const_u32_u32::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_Block_ptr_BlockPhis_Hash_Eq = ZoneAbslFlatHashMap<
    *mut Block,
    TurboshaftGraphBuildingInterface_BlockPhis,
    HashEq_Hash<*mut Block>,
    HashEq_Eq<*mut Block>,
>;

impl ZoneAbslFlatHashMap_Block_ptr_BlockPhis_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_01c07(this: *mut Self) {
        flat_hash_map_Block_ptr_98ca::absl_dtor_84c16(this as *mut flat_hash_map_Block_ptr_98ca);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_62ce4(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_Block_ptr_98ca::ctor_ZoneAllocator_pair_const_Block_ptr_BlockPhis_ref(
            this as *mut flat_hash_map_Block_ptr_98ca,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut Block>),
            rt::zeroed!(HashEq_Eq<*mut Block>),
            ZoneAllocator_pair_const_Block_ptr_BlockPhis::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_BlockIndex_780c = ZoneAbslFlatHashMap<
    BlockIndex,
    __Cr_optional_695cf<ZoneVector<pair_Variable_OpIndex>, __optional_move_base_4c2e>,
    Hash<BlockIndex>,
    __Cr_equal_to_7c429<BlockIndex>,
>;

impl ZoneAbslFlatHashMap_BlockIndex_780c {
    #[inline]
    pub unsafe fn internal_dtor_2716a(this: *mut Self) {
        flat_hash_map_BlockIndex_caf5::absl_dtor_173b4(this as *mut flat_hash_map_BlockIndex_caf5);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_e91cf(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_BlockIndex_caf5::ctor_Hash_BlockIndex_ref(
            this as *mut flat_hash_map_BlockIndex_caf5,
            bucket_count,
            rt::zeroed!(Hash<BlockIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<BlockIndex>),
            ZoneAllocator::<pair_const_BlockIndex_035c>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_MemoryAddress_a987 = ZoneAbslFlatHashMap<
    MemoryAddress,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    Hash<MemoryAddress>,
    __Cr_equal_to_7c429<MemoryAddress>,
>;

impl ZoneAbslFlatHashMap_MemoryAddress_a987 {
    #[inline]
    pub unsafe fn internal_dtor_29b21(this: *mut Self) {
        flat_hash_map_MemoryAddress_764a::absl_dtor_5a88a(this as *mut flat_hash_map_MemoryAddress_764a);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_eb2f7(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_MemoryAddress_764a::ctor_Hash_MemoryAddress_ref(
            this as *mut flat_hash_map_MemoryAddress_764a,
            bucket_count,
            rt::zeroed!(Hash<MemoryAddress>),
            rt::zeroed!(__Cr_equal_to_7c429<MemoryAddress>),
            ZoneAllocator_93c7::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_3844 =
    ZoneAbslFlatHashMap<OpIndex, ZoneVector<OpIndex>, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

impl ZoneAbslFlatHashMap_OpIndex_3844 {
    #[inline]
    pub unsafe fn internal_dtor_5cb3d(this: *mut Self) {
        flat_hash_map_OpIndex_d7c2::absl_dtor_4fdb3(this as *mut flat_hash_map_OpIndex_d7c2);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_47bec(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_d7c2::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_e54b2(
            this as *mut flat_hash_map_OpIndex_d7c2,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            ZoneAllocator::<pair_const_OpIndex_ZoneVector_OpIndex>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_BaseData_77c1 = ZoneAbslFlatHashMap<
    OpIndex,
    crate::src::compiler::turboshaft::late_load_elimination_reducer::BaseData,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
>;

impl ZoneAbslFlatHashMap_OpIndex_BaseData_77c1 {
    #[inline]
    pub unsafe fn internal_dtor_e725c(this: *mut Self) {
        flat_hash_map_OpIndex_BaseData_bb73::absl_dtor_90a18(this as *mut flat_hash_map_OpIndex_BaseData_bb73);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_ff2fc(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_BaseData_bb73::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_f2ff5(
            this as *mut flat_hash_map_OpIndex_BaseData_bb73,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            internal_ZoneAllocator_pair_const_OpIndex_BaseData_9e3c9::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_5bef =
    ZoneAbslFlatHashMap<OpIndex, BlockIndex, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

impl ZoneAbslFlatHashMap_OpIndex_5bef {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: flat_hash_map_OpIndex_a3fc::new_flat_hash_map_OpIndex_a3fc_ref(p1 as *mut flat_hash_map_OpIndex_a3fc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        flat_hash_map_OpIndex_a3fc::op_assign(
            this as *mut flat_hash_map_OpIndex_a3fc,
            p1 as *mut flat_hash_map_OpIndex_a3fc,
        );
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_7e014(this: *mut Self) {
        flat_hash_map_OpIndex_a3fc::absl_dtor_26b47(this as *mut flat_hash_map_OpIndex_a3fc);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_02409(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_a3fc::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_f2638(
            this as *mut flat_hash_map_OpIndex_a3fc,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            ZoneAllocator_pair_const_OpIndex_BlockIndex::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_5749 =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey_bool_NoKeyData, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

impl ZoneAbslFlatHashMap_OpIndex_5749 {
    #[inline]
    pub unsafe fn internal_dtor_061ec(this: *mut Self) {
        flat_hash_map_OpIndex_47ff::absl_dtor_464fa(this as *mut flat_hash_map_OpIndex_47ff);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_12e59(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_47ff::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_89748(
            this as *mut flat_hash_map_OpIndex_47ff,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            ZoneAllocator_5e4d::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_d640 =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey_MapMaskAndOr_NoKeyData, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

impl ZoneAbslFlatHashMap_OpIndex_d640 {
    #[inline]
    pub unsafe fn internal_dtor_279de(this: *mut Self) {
        flat_hash_map_OpIndex_d45b::absl_dtor_220f7(this as *mut flat_hash_map_OpIndex_d45b);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_9b566(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_d45b::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_54b49(
            this as *mut flat_hash_map_OpIndex_d45b,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            ZoneAllocator_9cbb::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_7e54 =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey_ValueType_NoKeyData, Hash<OpIndex>, __Cr_equal_to_7c429<OpIndex>>;

impl ZoneAbslFlatHashMap_OpIndex_7e54 {
    #[inline]
    pub unsafe fn internal_dtor_236f4(this: *mut Self) {
        flat_hash_map_OpIndex_e394::absl_dtor_4bc1d(this as *mut flat_hash_map_OpIndex_e394);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_c159d(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_e394::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_3c18e(
            this as *mut flat_hash_map_OpIndex_e394,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            ZoneAllocator_6244::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_OpIndex_5579 = ZoneAbslFlatHashMap<
    OpIndex,
    *mut StringEscapeAnalysisReducer_6c3f_Deduplicator,
    Hash<OpIndex>,
    __Cr_equal_to_7c429<OpIndex>,
>;

impl ZoneAbslFlatHashMap_OpIndex_5579 {
    #[inline]
    pub unsafe fn internal_dtor_eb45f(this: *mut Self) {
        flat_hash_map_OpIndex_d12c::absl_dtor_7b7f3(this as *mut flat_hash_map_OpIndex_d12c);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_6cfa2(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_OpIndex_d12c::absl_ctor_usize_Hash_OpIndex_ref_equal_to_OpIndex_ref_Zon_ffb5c(
            this as *mut flat_hash_map_OpIndex_d12c,
            bucket_count,
            rt::zeroed!(Hash<OpIndex>),
            rt::zeroed!(__Cr_equal_to_7c429<OpIndex>),
            ZoneAllocator_3338::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_V_String__2740 = ZoneAbslFlatHashMap<
    V<String_>,
    pair<StringEscapeAnalysisReducer_6c3f_ElidedStringPart, StringEscapeAnalysisReducer_6c3f_ElidedStringPart>,
    Hash<V<String_>>,
    __Cr_equal_to_7c429<V<String_>>,
>;

impl ZoneAbslFlatHashMap_V_String__2740 {
    #[inline]
    pub unsafe fn internal_dtor_5dac7(this: *mut Self) {
        flat_hash_map_V_String__0b86::absl_dtor_a2942(this as *mut flat_hash_map_V_String__0b86);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_da750(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_V_String__0b86::ctor_Hash_V_String__ref(
            this as *mut flat_hash_map_V_String__0b86,
            bucket_count,
            rt::zeroed!(Hash<V<String_>>),
            rt::zeroed!(__Cr_equal_to_7c429<V<String_>>),
            ZoneAllocator::<pair_const_V_String__c781>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_BasicBlock_ptr_5568 = ZoneAbslFlatHashMap<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    *mut ZoneVector_pair_Phi_ptr_Key,
    HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

impl ZoneAbslFlatHashMap_BasicBlock_ptr_5568 {
    #[inline]
    pub unsafe fn internal_dtor_c2053(this: *mut Self) {
        flat_hash_map_BasicBlock_ptr_3096::absl_dtor_6d659(this as *mut flat_hash_map_BasicBlock_ptr_3096);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_b9a3c(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_BasicBlock_ptr_3096::ctor_ZoneAllocator_7189_ref(
            this as *mut flat_hash_map_BasicBlock_ptr_3096,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            rt::zeroed!(HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            ZoneAllocator_7189::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_BasicBlock_ptr_0d2e = ZoneAbslFlatHashMap<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    SnapshotTable_MaybeSnapshot<*mut ValueNode, ObjectField>,
    HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

impl ZoneAbslFlatHashMap_BasicBlock_ptr_0d2e {
    #[inline]
    pub unsafe fn internal_dtor_99f8b(this: *mut Self) {
        flat_hash_map_BasicBlock_ptr_bd10::absl_dtor_6249b(this as *mut flat_hash_map_BasicBlock_ptr_bd10);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_b040b(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_BasicBlock_ptr_bd10::ctor_ZoneAllocator_941c_ref(
            this as *mut flat_hash_map_BasicBlock_ptr_bd10,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            rt::zeroed!(HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            ZoneAllocator::<pair_BasicBlock_ptr_MaybeSnapshot>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_BasicBlock_ptr_1757 = ZoneAbslFlatHashMap<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

impl ZoneAbslFlatHashMap_BasicBlock_ptr_1757 {
    #[inline]
    pub unsafe fn internal_dtor_bc5f6(this: *mut Self) {
        flat_hash_map_BasicBlock_ptr_7442::absl_dtor_81ce2(this as *mut flat_hash_map_BasicBlock_ptr_7442);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_cab1f(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_BasicBlock_ptr_7442::ctor_ZoneAllocator_5449_ref(
            this as *mut flat_hash_map_BasicBlock_ptr_7442,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            rt::zeroed!(HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            ZoneAllocator_5449::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_DeoptFrame_ptr_9842 =
    ZoneAbslFlatHashMap<*mut DeoptFrame, pair<Register, i32>, HashEq_Hash<*mut DeoptFrame>, HashEq_Eq<*mut DeoptFrame>>;

pub type ZoneAbslFlatHashMap_7a60 = ZoneAbslFlatHashMap<
    *mut InlinedAllocation,
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
>;

impl ZoneAbslFlatHashMap_7a60 {
    #[inline]
    pub unsafe fn internal_dtor_76477(this: *mut Self) {
        flat_hash_map_8427::absl_dtor_cf30a(this as *mut flat_hash_map_8427);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_6ea13(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_8427::ctor_ZoneAllocator_eebc_ref(
            this as *mut flat_hash_map_8427,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut InlinedAllocation>),
            rt::zeroed!(HashEq_Eq<*mut InlinedAllocation>),
            ZoneAllocator_eebc::new(zone),
        );
    }
}

pub type Candidates = ZoneAbslFlatHashMap<
    *mut InlinedAllocation,
    CandidateStatus,
    HashEq_Hash<*mut InlinedAllocation>,
    HashEq_Eq<*mut InlinedAllocation>,
>;

impl Candidates {
    #[inline]
    pub unsafe fn internal_dtor_73774(this: *mut Self) {
        flat_hash_map_b0d9::absl_dtor_6838d(this as *mut flat_hash_map_b0d9);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_5c728(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_b0d9::ctor(
            this as *mut flat_hash_map_b0d9,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut InlinedAllocation>),
            rt::zeroed!(HashEq_Eq<*mut InlinedAllocation>),
            ZoneAllocator_1b93::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_1501 = ZoneAbslFlatHashMap<
    *mut LoadTaggedField,
    *mut ValueNode,
    HashEq_Hash<*mut LoadTaggedField>,
    HashEq_Eq<*mut LoadTaggedField>,
>;

impl ZoneAbslFlatHashMap_1501 {
    #[inline]
    pub unsafe fn internal_dtor_a7718(this: *mut Self) {
        flat_hash_map_d656::absl_dtor_5082b(this as *mut flat_hash_map_d656);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_0c91d(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_d656::ctor_ZoneAllocator_2516_ref(
            this as *mut flat_hash_map_d656,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut LoadTaggedField>),
            rt::zeroed!(HashEq_Eq<*mut LoadTaggedField>),
            ZoneAllocator_2516::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_NodeBase_ptr_Snapshot_Hash_Eq = ZoneAbslFlatHashMap<
    *mut NodeBase,
    SnapshotTable_Snapshot<*mut ValueNode, ObjectField>,
    HashEq_Hash<*mut NodeBase>,
    HashEq_Eq<*mut NodeBase>,
>;

impl ZoneAbslFlatHashMap_NodeBase_ptr_Snapshot_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_e90b9(this: *mut Self) {
        flat_hash_map_NodeBase_ptr_c67a::absl_dtor_ee173(this as *mut flat_hash_map_NodeBase_ptr_c67a);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_6d638(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_NodeBase_ptr_c67a::ctor_ZoneAllocator_pair_const_NodeBase_ptr_Snapshot_ref(
            this as *mut flat_hash_map_NodeBase_ptr_c67a,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut NodeBase>),
            rt::zeroed!(HashEq_Eq<*mut NodeBase>),
            ZoneAllocator::<pair_NodeBase_ptr_Snapshot>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_ObjectField_Key_0bf9 =
    ZoneAbslFlatHashMap<ObjectField, Key, Hash<ObjectField>, __Cr_equal_to_7c429<ObjectField>>;

impl ZoneAbslFlatHashMap_ObjectField_Key_0bf9 {
    #[inline]
    pub unsafe fn internal_dtor_512ff(this: *mut Self) {
        flat_hash_map_ObjectField_Key_4806::absl_dtor_394be(this as *mut flat_hash_map_ObjectField_Key_4806);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_93c78(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_ObjectField_Key_4806::ctor_Hash_ObjectField_ref(
            this as *mut flat_hash_map_ObjectField_Key_4806,
            bucket_count,
            rt::zeroed!(Hash<ObjectField>),
            rt::zeroed!(__Cr_equal_to_7c429<ObjectField>),
            ZoneAllocator_pair_const_ObjectField_Key::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_Phi_ptr_34c3 =
    ZoneAbslFlatHashMap<*mut Phi, SnapshotTableKey_ValueNode_ptr_NoKeyData, HashEq_Hash<*mut Phi>, HashEq_Eq<*mut Phi>>;

impl ZoneAbslFlatHashMap_Phi_ptr_34c3 {
    #[inline]
    pub unsafe fn internal_dtor_1bb87(this: *mut Self) {
        flat_hash_map_Phi_ptr_9637::absl_dtor_34245(this as *mut flat_hash_map_Phi_ptr_9637);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_54ba1(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_Phi_ptr_9637::ctor_ZoneAllocator_f68d_ref(
            this as *mut flat_hash_map_Phi_ptr_9637,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut Phi>),
            rt::zeroed!(HashEq_Eq<*mut Phi>),
            ZoneAllocator_f68d::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq =
    ZoneAbslFlatHashMap<*mut Phi, *mut Phi, HashEq_Hash<*mut Phi>, HashEq_Eq<*mut Phi>>;

impl rt::Destroy for ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq) {
        ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq::internal_dtor_7d296(this)
    }
}

impl ZoneAbslFlatHashMap_Phi_ptr_Phi_ptr_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_7d296(this: *mut Self) {
        flat_hash_map_Phi_ptr_Phi_ptr_3a72::absl_dtor_18b52(this as *mut flat_hash_map_Phi_ptr_Phi_ptr_3a72);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_14e42(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_Phi_ptr_Phi_ptr_3a72::ctor_ZoneAllocator_pair_const_Phi_ptr_Phi_ptr_ref(
            this as *mut flat_hash_map_Phi_ptr_Phi_ptr_3a72,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut Phi>),
            rt::zeroed!(HashEq_Eq<*mut Phi>),
            ZoneAllocator_pair_const_Phi_ptr_Phi_ptr::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq =
    ZoneAbslFlatHashMap<*mut ValueNode, isize, HashEq_Hash<*mut ValueNode>, HashEq_Eq<*mut ValueNode>>;

impl ZoneAbslFlatHashMap_ValueNode_ptr_isize_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_699f9(this: *mut Self) {
        flat_hash_map_ValueNode_ptr_810b::absl_dtor_97328(this as *mut flat_hash_map_ValueNode_ptr_810b);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_424a4(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_ValueNode_ptr_810b::ctor_ZoneAllocator_pair_const_ValueNode_ptr_isize_ref(
            this as *mut flat_hash_map_ValueNode_ptr_810b,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut ValueNode>),
            rt::zeroed!(HashEq_Eq<*mut ValueNode>),
            ZoneAllocator_pair_const_ValueNode_ptr_isize::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_ValueNode_ptr_d2f7 = ZoneAbslFlatHashMap<
    *mut ValueNode,
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    HashEq_Hash<*mut ValueNode>,
    HashEq_Eq<*mut ValueNode>,
>;

impl ZoneAbslFlatHashMap_ValueNode_ptr_d2f7 {
    #[inline]
    pub unsafe fn internal_dtor_3d536(this: *mut Self) {
        flat_hash_map_ValueNode_ptr_06ad::absl_dtor_fd412(this as *mut flat_hash_map_ValueNode_ptr_06ad);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_63d0a(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_ValueNode_ptr_06ad::ctor_ZoneAllocator_40c4_ref(
            this as *mut flat_hash_map_ValueNode_ptr_06ad,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut ValueNode>),
            rt::zeroed!(HashEq_Eq<*mut ValueNode>),
            ZoneAllocator_40c4::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMap_ValueNode_ptr_dbe6 =
    ZoneAbslFlatHashMap<*mut ValueNode, *mut ValueNode, HashEq_Hash<*mut ValueNode>, HashEq_Eq<*mut ValueNode>>;

impl ZoneAbslFlatHashMap_ValueNode_ptr_dbe6 {
    #[inline]
    pub unsafe fn internal_dtor_90498(this: *mut Self) {
        flat_hash_map_ValueNode_ptr_797e::absl_dtor_8199e(this as *mut flat_hash_map_ValueNode_ptr_797e);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_8e41a(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_ValueNode_ptr_797e::ctor_ZoneAllocator_3672_ref(
            this as *mut flat_hash_map_ValueNode_ptr_797e,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut ValueNode>),
            rt::zeroed!(HashEq_Eq<*mut ValueNode>),
            ZoneAllocator_3672::new(zone),
        );
    }
}

impl ZoneAbslFlatHashMap_ae9c {
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_7159a(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_dae9::ctor_ZoneAllocator_3628_ref(
            this as *mut flat_hash_map_dae9,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*const Instruction>),
            rt::zeroed!(HashEq_Eq<*const Instruction>),
            ZoneAllocator_3628::new(zone),
        );
    }
}

impl ZoneAbslFlatHashMap_DeoptFrame_ptr_9842 {
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_d0002(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_map_DeoptFrame_ptr_79aa::ctor_ZoneAllocator_de54_ref(
            this as *mut flat_hash_map_DeoptFrame_ptr_79aa,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut DeoptFrame>),
            rt::zeroed!(HashEq_Eq<*mut DeoptFrame>),
            ZoneAllocator::<pair_DeoptFrame_ptr_pair_Register_i32>::new(zone),
        );
    }
}

/// A wrapper subclass for absl::flat_hash_set to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAbslFlatHashSet<K, Hash, KeyEqual> {
    pub base: flat_hash_set<
        K,
        Hash,
        KeyEqual,
        ZoneAllocator<K>,
        container_internal_raw_hash_set_61e2b<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
    >,
    pub _of: std::marker::PhantomData<(K, Hash, KeyEqual)>,
}

pub type ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 = ZoneAbslFlatHashSet<u32, Hash<u32>, __Cr_equal_to_7c429<u32>>;

pub type ZoneAbslFlatHashSet_V_None__c8df =
    ZoneAbslFlatHashSet<V<None_>, Hash<V<None_>>, __Cr_equal_to_7c429<V<None_>>>;

impl ZoneAbslFlatHashSet_V_None__c8df {
    #[inline]
    pub unsafe fn internal_dtor_29302(this: *mut Self) {
        flat_hash_set_V_None__bd4c::absl_dtor_c3aa2(this as *mut flat_hash_set_V_None__bd4c);
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_39c0c(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_set_V_None__bd4c::ctor_usize_Hash_V_None__ref_equal_to_V_None__ref_Zon(
            this as *mut flat_hash_set_V_None__bd4c,
            bucket_count,
            rt::zeroed!(Hash<V<None_>>),
            rt::zeroed!(__Cr_equal_to_7c429<V<None_>>),
            ZoneAllocator::<V<None_>>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq = ZoneAbslFlatHashSet<
    *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
    HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>,
>;

impl<T: Copy> ZoneAbslFlatHashSet<*mut T, HashEq_Hash<*mut T>, HashEq_Eq<*mut T>> {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: flat_hash_set::<
                *mut T,
                HashEq_Hash<*mut T>,
                HashEq_Eq<*mut T>,
                ZoneAllocator<*mut T>,
                container_internal_raw_hash_set_61e2b<
                    FlatHashSetPolicy<*mut T>,
                    HashEq_Hash<*mut T>,
                    HashEq_Eq<*mut T>,
                    ZoneAllocator<*mut T>,
                >,
            >::absl_new_T_61619(
                p1 as *mut flat_hash_set<
                    *mut T,
                    HashEq_Hash<*mut T>,
                    HashEq_Eq<*mut T>,
                    ZoneAllocator<*mut T>,
                    container_internal_raw_hash_set_61e2b<
                        FlatHashSetPolicy<*mut T>,
                        HashEq_Hash<*mut T>,
                        HashEq_Eq<*mut T>,
                        ZoneAllocator<*mut T>,
                    >,
                >,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl ZoneAbslFlatHashSet_BasicBlock_ptr_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_62a40(this: *mut Self) {
        flat_hash_set_BasicBlock_ptr_bb95::absl_dtor_c1ab2(this as *mut flat_hash_set_BasicBlock_ptr_bb95);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_24cb3(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_set_BasicBlock_ptr_bb95::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_BasicBlock_(
            this as *mut flat_hash_set_BasicBlock_ptr_bb95,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            rt::zeroed!(HashEq_Eq<*mut crate::src::maglev::maglev_basic_block::BasicBlock>),
            ZoneAllocator::<*mut crate::src::maglev::maglev_basic_block::BasicBlock>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq =
    ZoneAbslFlatHashSet<*mut DeoptFrame, HashEq_Hash<*mut DeoptFrame>, HashEq_Eq<*mut DeoptFrame>>;

pub type ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq =
    ZoneAbslFlatHashSet<*mut Phi, HashEq_Hash<*mut Phi>, HashEq_Eq<*mut Phi>>;

impl ZoneAbslFlatHashSet_Phi_ptr_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_4916d(this: *mut Self) {
        flat_hash_set_Phi_ptr_Hash_Eq_c5dd::absl_dtor_c3f43(this as *mut flat_hash_set_Phi_ptr_Hash_Eq_c5dd);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_173c8(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_set_Phi_ptr_Hash_Eq_c5dd::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_Phi_ptr_ref(
            this as *mut flat_hash_set_Phi_ptr_Hash_Eq_c5dd,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut Phi>),
            rt::zeroed!(HashEq_Eq<*mut Phi>),
            ZoneAllocator::<*mut Phi>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq =
    ZoneAbslFlatHashSet<*mut ValueNode, HashEq_Hash<*mut ValueNode>, HashEq_Eq<*mut ValueNode>>;

impl rt::Destroy for ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq) {
        ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq::internal_dtor_5f7ec(this)
    }
}

impl ZoneAbslFlatHashSet_ValueNode_ptr_Hash_Eq {
    #[inline]
    pub unsafe fn internal_dtor_5f7ec(this: *mut Self) {
        flat_hash_set_ValueNode_ptr_47b4::absl_dtor_02d29(this as *mut flat_hash_set_ValueNode_ptr_47b4);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_b09a3(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_set_ValueNode_ptr_47b4::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_ValueNode_p(
            this as *mut flat_hash_set_ValueNode_ptr_47b4,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut ValueNode>),
            rt::zeroed!(HashEq_Eq<*mut ValueNode>),
            ZoneAllocator::<*mut ValueNode>::new(zone),
        );
    }
}

impl ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_1416e(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_set_u32_Hash_u32_bae3::ctor_usize_Hash_u32_ref_equal_to_u32_ref_ZoneAllocat(
            this as *mut flat_hash_set_u32_Hash_u32_bae3,
            bucket_count,
            rt::zeroed!(Hash<u32>),
            rt::zeroed!(__Cr_equal_to_7c429<u32>),
            ZoneAllocator::<u32>::new(zone),
        );
    }
}

impl ZoneAbslFlatHashSet_DeoptFrame_ptr_Hash_Eq {
    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_usize_863e6(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        flat_hash_set_DeoptFrame_ptr_3a4e::ctor_usize_Hash_ref_Eq_ref_ZoneAllocator_DeoptFrame_(
            this as *mut flat_hash_set_DeoptFrame_ptr_3a4e,
            bucket_count,
            rt::zeroed!(HashEq_Hash<*mut DeoptFrame>),
            rt::zeroed!(HashEq_Eq<*mut DeoptFrame>),
            ZoneAllocator::<*mut DeoptFrame>::new(zone),
        );
    }
}

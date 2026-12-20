// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::array::array;
use crate::lib::functional::{EqualToI32I8, EqualToIsize, equal_to, less};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::list::{__list_node, list_2};
use crate::lib::map::__map_value_compare;
use crate::lib::memory::unique_ptr_2;
use crate::lib::optional::{optional, optional_2};
use crate::lib::queue::queue;
use crate::lib::set::set;
use crate::lib::stack::stack;
use crate::lib::tree::{
    Call_2, CopyConstructTree, TreeCopyAssignTreeClosure, __tree_2, __tree_node, __tree_node_2, __tree_node_destructor,
    __tree_tree_deleter,
};
use crate::lib::tuple::tuple_2;
use crate::lib::unordered_set::unordered_set;
use crate::lib::utility::pair;
use crate::opaque::{SharedFlagTag, __value_type};
use crate::src::base::{address_region, iterator};
use crate::src::base::hashing::{HashI32I8, HashIsizeI8, hash};
use crate::src::base::logging::check;
use crate::src::base::small_vector::{AssignMove_2, Begin, End, PushBack, Rbegin, Rend, Resize_2};
use crate::src::codegen::signature::Signature;
use crate::src::compiler::backend::move_optimizer::MigrateMovesDummy;
use crate::src::handles::handles::{Handle, HandleEqualTo, HandleHash};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{P, Value_2};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducerBranchEliminationReducerGraphVisitor, EmitProjectionReducerDeadCodeEliminationReducer,
    EmitProjectionReducerDuplicationOptimizationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerVariableReducer, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
#[cfg(feature = "v8")]
use crate::lib::deque::DequeRecyclingZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::forward_list::{__forward_list_base, forward_list};
#[cfg(feature = "v8")]
use crate::lib::functional::{EqualToOpIndex, LessNode};
#[cfg(feature = "v8")]
use crate::lib::hash_table::HashTableZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::map::MapPairZoneAllocator;
#[cfg(feature = "v8")]
use crate::lib::optional::OptionalMoveBaseVariablePairZoneVector;
#[cfg(feature = "v8")]
use crate::lib::tree::{TreeNodeSourceTextModule, TreeNodeStoreOp};
#[cfg(feature = "v8")]
use crate::lib::tuple::TupleI32Void;
#[cfg(feature = "v8")]
use crate::lib::unordered_map::UnorderedMapPairZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::ast::ast::{
    ArrayLiteralBoilerplateBuilder, Call, ClassLiteral, Expression, FunctionLiteral, GetTemplateObject,
    NativeFunctionLiteral, New, ObjectLiteralBoilerplateBuilder,
};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::Construct;
#[cfg(feature = "v8")]
use crate::src::ast::ast_value_factory::AstRawString;
#[cfg(feature = "v8")]
use crate::src::ast::modules::{
    AstModuleRequest, AstRawStringComparer, ModuleRequestComparer, SourceTextModuleDescriptorEntry,
};
#[cfg(feature = "v8")]
use crate::src::ast::scopes::Scope;
#[cfg(feature = "v8")]
use crate::src::base::small_map;
#[cfg(feature = "v8")]
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
#[cfg(feature = "v8")]
use crate::src::base::hashing::HashValueNode;
#[cfg(feature = "v8")]
use crate::src::base::intrusive_set::IntrusiveSet;
#[cfg(feature = "v8")]
use crate::src::base::memcopy::{mem_copy, mem_move};
#[cfg(feature = "v8")]
use crate::src::base::small_map::{
    SmallMap, SmallMapChooseOneOfTwoPredecessorStatesDummy, SmallMapI32TopLevelLiveRange, SmallMapMigrateMovesDummy,
};
#[cfg(feature = "v8")]
use crate::src::base::small_vector::SmallVectorZoneAllocator;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::codegen::source_position::SourcePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::access_info::{Assign, ElementAccessInfo, PropertyAccessInfo};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::code_generator::TurbolizerInstructionStartInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, DeoptimizationEntry, Instruction, InstructionOperand, ParallelMove, RpoNumber,
    StateValueDescriptor,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector::{
    CachedStateValues, FrameStateInput, FrameStateInputEqual, FrameStateInputHash,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::MoveKey;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, DelayedInsertionMapCompare,
    TopLevelLiveRange, TopLevelLiveRangeComparator, UseInterval, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, DelayedAssessments, OperandAsKeyLess, PendingAssessment,
};
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
#[cfg(feature = "v8")]
use crate::src::compiler::compilation_dependencies::{
    CompilationDependency, CompilationDependencyEqual, CompilationDependencyHash,
};
#[cfg(feature = "v8")]
use crate::src::compiler::control_path_state::{ControlPathState, NodeUniqueness};
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::{Variable, VariableTrackerState, VirtualObject};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis_reducer::{NodeEquals, NodeHashCode};
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceEqual, FeedbackSourceHash};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_heap_broker::{PropertyAccessTarget, PropertyAccessTargetEqual, PropertyAccessTargetHash};
#[cfg(feature = "v8")]
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
#[cfg(feature = "v8")]
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::loop_analysis::LoopTreeLoop;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap;
#[cfg(feature = "v8")]
use crate::src::compiler::processed_feedback::ProcessedFeedback;
#[cfg(feature = "v8")]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_lowering_verifier::PerNodeData;
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::FieldAccess;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{late_load_elimination_reducer, wasm_load_elimination_reducer};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer, EmitProjectionReducerGraphVisitorGraphVisitor,
    EmitProjectionReducerGraphVisitorReschedulingReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::{BranchEliminationReducer, KnownCondition};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::copying_phase::GraphVisitorBlockToClone;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    Destroy, TurboshaftSpecialRPONumbererLoopInfo, TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerStackBottom;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationReducerGraphEmitter, LateLoadEliminationReducer_2, MapMaskAndOr, MemoryAddress,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_finder::{BlockCmp, LoopFinderLoopInfo};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    IterationCount, LoopStackCheckElisionReducer, LoopUnrollingReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducerBranchEliminationReducer,
    MachineOptimizationReducerMemoryOptimizationReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, LoadOp, Operation, Simd128ReplaceLaneOp, Simd128ShuffleOp, StoreOp, VariableData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::select_lowering_reducer::{
    SelectLoweringReducer,
    SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoKeyData, SnapshotTableEntry, SnapshotTableKey, SnapshotTableKeyKeyDataOpIndex,
    SnapshotTableKeyKeyDataOpIndex_2, SnapshotTableKeyMaybeRedundantStoresKeyData, SnapshotTableKeyObjectField,
    SnapshotTableKeyVariableData, SnapshotTableSnapshot, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresKeyData, StoreObservability, StoreStoreEliminationReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducer, StringEscapeAnalysisReducerDeduplicator,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerSimplifiedOptimizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerGetActiveLoopVariablesIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    BaseData, OffsetListTraits, WasmLoadEliminationReducer, WasmMemoryAddress,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::{
    PackNode, ShufflePackNode, StoreInfoCompare, StoreLoadInfo, WasmRevecReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{DemandedBytes, WasmShuffleReducer};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::zone::zone_containers::MIN_CAPACITY;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::frame_translation_builder;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::frame_translation_builder::{
    FrameTranslationBuilderInstruction, New_2, New_3, New_4, SignedOperand, UnsignedOperand,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
#[cfg(feature = "v8")]
use crate::src::handles::handles::HandleByteArrayFixedUInt16Array;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_label::BytecodeLabel;
#[cfg(feature = "v8")]
use crate::src::interpreter::bytecode_register::Register;
#[cfg(feature = "v8")]
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
#[cfg(feature = "v8")]
use crate::src::maglev::{maglev_basic_block, maglev_ir};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{DeoptFrame, Field, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
#[cfg(feature = "v8")]
use crate::src::objects::module::{ModuleHash, ModuleInState};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::Representation;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedSmi};
#[cfg(feature = "v8")]
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::ScannerLocation;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, CharacterRange, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::{CaptureNameLess, ParseMode};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module;
#[cfg(feature = "v8")]
use crate::src::wasm::inlining_tree::InliningTree;
#[cfg(feature = "v8")]
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::TypeDefinition;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilderWasmDataSegment, WasmModuleBuilderWasmElemSegment};
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::HashOpIndex;

/// A drop-in replacement for std::vector that uses a Zone for its allocations,
/// and (contrary to a std::vector subclass with custom allocator) gives us
/// precise control over its implementation and performance characteristics.
///
/// When working on this code, keep the following rules of thumb in mind:
/// - Everything between {data} and {end} (exclusive) is a live instance of T.
///   When writing to these slots, use the {CopyingOverwrite} or
///   {MovingOverwrite} helpers.
/// - Everything between {end} (inclusive) and {capacity} (exclusive) is
///   considered uninitialized memory. When writing to these slots, use the
///   {copy_to_new_storage} or {MoveToNewStorage} helpers. Obviously, also use
///   these helpers to initialize slots in newly allocated backing stores.
/// - When shrinking, call ~T on all slots between the new and the old position
///   of {end} to maintain the above invariant. Also call ~T on all slots in
///   discarded backing stores.
/// - The interface offered by {ZoneVector} should be a subset of
///   {std::vector}'s API, so that calling code doesn't need to be aware of
///   ZoneVector's implementation details and can assume standard C++ behavior.
///   (It's okay if we don't support everything that std::vector supports; we
///   can fill such gaps when use cases arise.)
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector<T> {
    pub zone: *mut Zone,
    pub data: *mut T,
    pub end: *mut T,
    pub capacity: *mut T,
}

#[cfg(feature = "v8")]
pub type ZoneVectorNodePtrArray = ZoneVector<array<*mut Node, 8>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotTableSnapshotOptional = ZoneVector<optional<SnapshotTableSnapshot<Type>>>;

#[cfg(feature = "v8")]
pub type ZoneVectorAstRawString = ZoneVector<pair<*const AstRawString, *mut Expression>>;

#[cfg(feature = "v8")]
pub type ZoneVectorBlock = ZoneVector<pair<*const Block, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOperation = ZoneVector<pair<*const Operation, DemandedBytes>>;

#[cfg(feature = "v8")]
pub type ZoneVectorI32PairI32 = ZoneVector<pair<i32, i32>>;

#[cfg(feature = "v8")]
pub type ZoneVectorI32PairNode = ZoneVector<pair<i32, *mut maglev_ir::Node>>;

#[cfg(feature = "v8")]
pub type ZoneVectorU32 = ZoneVector<pair<u32, ValueType>>;

#[cfg(feature = "v8")]
pub type ZoneVectorArrayLiteralBoilerplateBuilder = ZoneVector<pair<*mut ArrayLiteralBoilerplateBuilder, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorCall = ZoneVector<pair<*mut Call, *mut Scope>>;

#[cfg(feature = "v8")]
pub type ZoneVectorClassLiteral = ZoneVector<pair<*mut ClassLiteral, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorFunctionLiteral = ZoneVector<pair<*mut FunctionLiteral, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorGetTemplateObject = ZoneVector<pair<*mut GetTemplateObject, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorNativeFunctionLiteral = ZoneVector<pair<*mut NativeFunctionLiteral, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorObjectLiteralBoilerplateBuilder = ZoneVector<pair<*mut ObjectLiteralBoilerplateBuilder, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorProtoAssignmentSeqBuilder = ZoneVector<pair<*mut ProtoAssignmentSeqBuilder, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSmi = ZoneVector<pair<TaggedSmi, u32>>;

#[cfg(feature = "v8")]
pub type ZoneVectorBasicBlock = ZoneVector<pair<*mut BasicBlock, usize>>;

#[cfg(feature = "v8")]
pub type ZoneVectorFieldAccess = ZoneVector<pair<FieldAccess, *mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneVectorNodePtrPair = ZoneVector<pair<*mut Node, Representation>>;

#[cfg(feature = "v8")]
pub type ZoneVectorTopLevelLiveRange = ZoneVector<pair<*mut TopLevelLiveRange, i32>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOpIndexPairI32 = ZoneVector<pair<OpIndex, i32>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOpIndexPairInstructionOperand = ZoneVector<pair<OpIndex, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOpIndexPairOpIndex = ZoneVector<pair<OpIndex, OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneVectorVariable = ZoneVector<pair<SnapshotTableKeyVariableData, OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneVectorPhi = ZoneVector<pair<*mut Phi, SnapshotTableKeyObjectField>>;

#[cfg(feature = "v8")]
pub type ZoneVectorModuleTypeIndex = ZoneVector<pair<ModuleTypeIndex, u32>>;

#[cfg(feature = "v8")]
pub type ZoneVectorBranchCondition =
    ZoneVector<ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>>;

#[cfg(feature = "v8")]
pub type ZoneVectorNodeWithType =
    ZoneVector<ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone = ZoneVector<
    GraphVisitorBlockToClone<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_2 =
    ZoneVector<GraphVisitorBlockToClone<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_3 = ZoneVector<
    GraphVisitorBlockToClone<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_4 =
    ZoneVector<GraphVisitorBlockToClone<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_5 = ZoneVector<
    GraphVisitorBlockToClone<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_6 =
    ZoneVector<GraphVisitorBlockToClone<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_7 = ZoneVector<
    GraphVisitorBlockToClone<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "v8")]
pub type ZoneVectorBlockToClone_8 =
    ZoneVector<GraphVisitorBlockToClone<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>>;

#[cfg(feature = "v8")]
pub type ZoneVectorBlockToClone_9 =
    ZoneVector<GraphVisitorBlockToClone<LoopStackCheckElisionReducer<LoopUnrollingReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_10 =
    ZoneVector<GraphVisitorBlockToClone<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_11 =
    ZoneVector<GraphVisitorBlockToClone<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_12 =
    ZoneVector<GraphVisitorBlockToClone<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_13 = ZoneVector<
    GraphVisitorBlockToClone<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone_14 = ZoneVector<
    GraphVisitorBlockToClone<WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>>,
>;

#[cfg(feature = "v8")]
pub type ZoneVectorBlockToClone_15 =
    ZoneVector<GraphVisitorBlockToClone<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>>;

#[cfg(feature = "v8")]
pub type ZoneVectorBlockToClone_16 =
    ZoneVector<GraphVisitorBlockToClone<WasmLoweringReducer<StringEscapeAnalysisReducer>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorLayeredHashMapEntry =
    ZoneVector<*mut LayeredHashMapEntry<KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorSnapshotData = ZoneVector<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorSnapshotData_2 =
    ZoneVector<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotTableSnapshot = ZoneVector<SnapshotTableSnapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotData_3 = ZoneVector<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotTableSnapshot_2 = ZoneVector<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotData_4 = ZoneVector<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotTableSnapshot_3 =
    ZoneVector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotData_5 =
    ZoneVector<*mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotTableSnapshot_4 =
    ZoneVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotData_6 =
    ZoneVector<*mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorSnapshotData_7 = ZoneVector<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBool = ZoneVector<*mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorI32SnapshotTableEntryPtr =
    ZoneVector<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOpIndexSnapshotTableEntryPtr = ZoneVector<*mut SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOpIndexSnapshotTableEntryPtr_2 = ZoneVector<*mut SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorOpIndexSnapshotTableEntryPtr_3 =
    ZoneVector<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorStoreObservability =
    ZoneVector<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type ZoneVectorValueNode = ZoneVector<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
impl<T: Copy> ZoneVector<T> {
    /// Constructs an empty vector.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone,
            data: std::ptr::null_mut::<T>(),
            end: std::ptr::null_mut::<T>(),
            capacity: std::ptr::null_mut::<T>(),
        }
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// constructed via the default constructor.
    #[inline]
    pub unsafe fn with_size_usize_zone_2(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<T>(zone, size) } else { std::ptr::null_mut::<T>() },
            end: std::ptr::null_mut::<T>(),
            capacity: std::ptr::null_mut::<T>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, rt::zeroed::<T>());
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// having the value {def}.
    #[inline]
    pub unsafe fn with_size_and_def_2(size: usize, def: T, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array_2::<T>(zone, size) } else { std::ptr::null_mut::<T>() },
            end: std::ptr::null_mut::<T>(),
            capacity: std::ptr::null_mut::<T>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with the contents of the given
    /// initializer list.
    #[inline]
    pub unsafe fn with_list(list: initializer_list<T>, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: std::ptr::null_mut::<T>(),
            end: std::ptr::null_mut::<T>(),
            capacity: std::ptr::null_mut::<T>(),
        };
        let size = list.size();
        if size > 0 {
            this.data = Zone::allocate_array::<T>(zone, size);
            Self::copy_to_new_storage_src_ptr(&raw mut this, this.data, list.begin(), list.end());
        } else {
            this.data = std::ptr::null_mut::<T>();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        Self: Assign,
    {
        (*this).zone = (*other).zone;
        (*this).data = std::ptr::null_mut::<T>();
        (*this).end = std::ptr::null_mut::<T>();
        (*this).capacity = std::ptr::null_mut::<T>();
        <Self as Assign>::assign(this, other);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).zone = std::ptr::null_mut::<Zone>();
        (*this).data = std::ptr::null_mut::<T>();
        (*this).end = std::ptr::null_mut::<T>();
        (*this).capacity = std::ptr::null_mut::<T>();
        Self::assign_move(this, other);
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn assign_zone_vector(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let dst = (*this).data;
            let size = Self::size(other);
            if size != 0 {
                mem_copy(dst as *mut rt::c_void, src as *const rt::c_void, size.wrapping_mul(size_of::<T>()));
            }
            (*this).end = dst.add(size);
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<T>((*this).zone, new_cap);
                Self::copy_to_new_storage_src_ptr(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = std::ptr::null_mut::<T>();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn assign_zone_vector_zone_vector_2(this: *mut Self, other: *const Self) -> *mut Self
    where
        T: Assign,
        Self: EmplaceAt<T, *const T>,
    {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let mut dst = (*this).data;
            while dst < (*this).end && src < (*other).end {
                let a = src as *const T;
                <T as Assign>::assign(dst, a);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end {
                <Self as EmplaceAt<T, *const T>>::emplace_at(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end = dst;
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<T>((*this).zone, new_cap);
                Self::copy_to_new_storage_src(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = std::ptr::null_mut::<T>();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone.is_null() {
            (*this).zone = (*other).zone;
        }
        if !(*this).data.is_null() {}
        (*this).data = (*other).data;
        (*this).end = (*other).end;
        (*this).capacity = (*other).capacity;
        // {other.zone} may stay.
        (*other).capacity = std::ptr::null_mut::<T>();
        (*other).end = std::ptr::null_mut::<T>();
        (*other).data = (*other).end;
        this
    }

    #[inline]
    pub unsafe fn assign_usize(this: *mut Self, new_size: usize, value: *const T) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data.add(new_size);
            let assignable = (*this).data.add(Self::size(this).min(new_size));
            let mut p = (*this).data;
            while p < assignable {
                Self::copying_overwrite(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::copy_to_new_storage_2(this, p, value);
                p = p.add(1);
            }
            (*this).end = new_end;
        } else {
            Self::clear(this);
            Self::ensure_capacity(this, new_size);
            let new_end = (*this).data.add(new_size);
            let mut p = (*this).data;
            while p < new_end {
                Self::emplace_at(this, p, *value);
                p = p.add(1);
            }
            (*this).end = new_end;
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).data) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end == (*this).data }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity, (*this).data) as usize }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_cap: usize) { Self::ensure_capacity(this, new_cap); }

    #[inline]
    pub unsafe fn reserve_3(this: *mut Self, new_cap: usize) { Self::ensure_capacity_2(this, new_cap); }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut T { (*this).data.add(pos) }

    #[inline]
    pub unsafe fn index(this: *mut Self, pos: usize) -> *mut T { Self::at(this, pos) }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).data }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).data }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).end }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const T) {
        Self::ensure_one_more_capacity(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline]
    pub unsafe fn push_back_2(this: *mut Self, value: *const T) {
        Self::ensure_one_more_capacity_2(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline]
    pub unsafe fn push_back_3(this: *mut Self, value: *const T)
    where
        Self: MoveToNewStorage<T>,
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::ensure_one_more_capacity_3(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at_ptr_2::<*const T>(this, v, value);
    }

    #[inline]
    pub unsafe fn push_back_move(this: *mut Self, value: *mut T) { Self::emplace_back(this, value); }

    #[inline]
    pub unsafe fn push_back_move_2(this: *mut Self, value: *mut T) { Self::emplace_back_move(this, value); }

    #[inline]
    pub unsafe fn push_back_move_3(this: *mut Self, value: *mut T)
    where
        Self: MoveToNewStorage<T>,
    {
        Self::emplace_back_move_2(this, value);
    }

    #[inline]
    pub unsafe fn push_back_move_4(this: *mut Self, value: *mut T)
    where
        Self: MoveToNewStorage<T>,
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::emplace_back_move_3(this, value);
    }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, args: *mut T) -> *mut T {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_move(this: *mut Self, args: *mut T) -> *mut T {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_move_2(this: *mut Self, args: *mut T) -> *mut T
    where
        Self: MoveToNewStorage<T>,
    {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_2<U: Copy, V: Copy>(this: *mut Self, args: *mut U, args_2: *mut V) -> *mut T
    where
        T: New<U, V>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <T as New<U, V>>::new(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_move_3(this: *mut Self, args: *mut T) -> *mut T
    where
        Self: MoveToNewStorage<T>,
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        <T as ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(ptr, args);
        ptr
    }

    #[inline]
    pub unsafe fn insert_ptr(this: *mut Self, pos: *const T, first: *const T, last: *const T) -> *mut T {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion(this, pos, count, &raw mut assignable);
        mem_copy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<T>()));
        position
    }

    #[inline]
    pub unsafe fn insert_ptr_3(this: *mut Self, pos: *const T, count: usize, value: *const T) -> *mut T {
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            Self::copying_overwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::emplace_at(this, dst, *value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn new_capacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data == (*this).capacity { MIN_CAPACITY } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_2(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_2(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_3(this: *mut Self)
    where
        Self: MoveToNewStorage<T>,
    {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_3(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_2(this: *mut Self, dst: *mut T, src: *const T) {
        Self::emplace_at(this, dst, *src);
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_2(this: *mut Self, dst: *mut T, src: *mut T) {
        Self::emplace_at(this, dst, *src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_ptr(this: *mut Self, dst: *mut T, src: *const T, src_end: *const T) {
        mem_copy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end(this: *mut Self, dst: *mut T, src: *mut T, src_end: *const T) {
        mem_copy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<T>()),
        );
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_ptr(
        this: *mut Self,
        mut dst: *mut T,
        mut src: *mut T,
        src_end: *const T,
    ) where
        Self: MoveToNewStorage<T>,
    {
        while (src as *const T) < src_end {
            <Self as MoveToNewStorage<T>>::move_to_new_storage(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<T>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }

    #[inline(never)]
    pub unsafe fn grow_3(this: *mut Self, minimum: usize)
    where
        Self: MoveToNewStorage<T>,
    {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<T>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end_ptr(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(
        this: *mut Self,
        pos: *const T,
        count: usize,
        assignable: *mut usize,
    ) -> *mut T {
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<T>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut T,
                    old_end,
                );
            }
            (*this).capacity = (*this).data.add(new_capacity);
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
                    to_shift.wrapping_mul(size_of::<T>()),
                );
            }
            (*this).end = (*this).end.add(count);
            return (*this).data.add(index);
        }
        (*this).data.add(index)
    }

    #[inline]
    pub unsafe fn emplace_at(this: *mut Self, target: *mut T, value: T) { rt::new_at(target, value); }

    #[inline]
    pub unsafe fn emplace_at_ptr_2<U: Copy>(this: *mut Self, target: *mut T, p1: U)
    where
        T: ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <T as ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(target, p1);
    }
}

#[cfg(feature = "v8")]
impl<A0: Copy> ZoneVector<A0> {
    #[inline]
    pub unsafe fn with_size(size: usize, zone: *mut Zone) -> Self
    where
        A0: scope::New,
    {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<A0>(zone, size) } else { std::ptr::null_mut::<A0>() },
            end: std::ptr::null_mut::<A0>(),
            capacity: std::ptr::null_mut::<A0>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, <A0 as scope::New>::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_size_and_def(size: usize, def: A0, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<A0>(zone, size) } else { std::ptr::null_mut::<A0>() },
            end: std::ptr::null_mut::<A0>(),
            capacity: std::ptr::null_mut::<A0>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_size_and_def_3(size: usize, def: *mut A0, zone: *mut Zone) -> Self
    where
        A0: ConstructCopy<*const A0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<A0>(zone, size) } else { std::ptr::null_mut::<A0>() },
            end: std::ptr::null_mut::<A0>(),
            capacity: std::ptr::null_mut::<A0>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at_ptr::<*const A0>(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_list_2(list: initializer_list<A0>, zone: *mut Zone) -> Self
    where
        Self: EmplaceAt<A0, *const A0>,
    {
        let mut this = Self {
            zone,
            data: std::ptr::null_mut::<A0>(),
            end: std::ptr::null_mut::<A0>(),
            capacity: std::ptr::null_mut::<A0>(),
        };
        let size = list.size();
        if size > 0 {
            this.data = Zone::allocate_array::<A0>(zone, size);
            Self::copy_to_new_storage_src(&raw mut this, this.data, list.begin(), list.end());
        } else {
            this.data = std::ptr::null_mut::<A0>();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_move_2(this: *mut Self, other: *mut Self)
    where
        A0: Destroy,
    {
        (*this).zone = std::ptr::null_mut::<Zone>();
        (*this).data = std::ptr::null_mut::<A0>();
        (*this).end = std::ptr::null_mut::<A0>();
        (*this).capacity = std::ptr::null_mut::<A0>();
        Self::assign_move_2(this, other);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        A0: Destroy,
    {
        let mut p = (*this).data;
        while p < (*this).end {
            <A0 as Destroy>::destroy(p);
            p = p.add(1);
        }
        if !(*this).data.is_null() {}
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_zone_vector_zone_vector(this: *mut Self, other: *const Self) -> *mut Self
    where
        A0: Destroy + ConstructCopy<*const A0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Self: EmplaceAt<A0, *const A0>,
    {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let mut dst = (*this).data;
            let mut p = (*this).data;
            while p < (*this).end {
                <A0 as Destroy>::destroy(p);
                p = p.add(1);
            }
            while src < (*other).end {
                Self::emplace_at_ptr::<*const A0>(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end = dst;
        } else {
            let mut p = (*this).data;
            while p < (*this).end {
                <A0 as Destroy>::destroy(p);
                p = p.add(1);
            }
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<A0>((*this).zone, new_cap);
                Self::copy_to_new_storage_src(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = std::ptr::null_mut::<A0>();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move_2(this: *mut Self, other: *mut Self) -> *mut Self
    where
        A0: Destroy,
    {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone.is_null() {
            (*this).zone = (*other).zone;
        }
        let mut p = (*this).data;
        while p < (*this).end {
            <A0 as Destroy>::destroy(p);
            p = p.add(1);
        }
        if !(*this).data.is_null() {}
        (*this).data = (*other).data;
        (*this).end = (*other).end;
        (*this).capacity = (*other).capacity;
        // {other.zone} may stay.
        (*other).capacity = std::ptr::null_mut::<A0>();
        (*other).end = std::ptr::null_mut::<A0>();
        (*other).data = (*other).end;
        this
    }

    #[inline]
    pub unsafe fn resize_usize_2(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, rt::zeroed::<A0>());
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn resize_usize_3(this: *mut Self, new_size: usize)
    where
        A0: scope::New,
    {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, <A0 as scope::New>::new());
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn resize_with_value_usize(this: *mut Self, new_size: usize, value: *const A0) {
        Self::ensure_capacity_2(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, *value);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn resize_with_value(this: *mut Self, new_size: usize, value: *const A0) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, *value);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const A0)
    where
        Self: CopyingOverwrite<A0> + EmplaceAt<A0, *const A0> + MoveToNewStorage<A0>,
        A0: Destroy + ConstructCopy<*const A0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data.add(new_size);
            let assignable = (*this).data.add(Self::size(this).min(new_size));
            let mut p = (*this).data;
            while p < assignable {
                <Self as CopyingOverwrite<A0>>::copying_overwrite(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::copy_to_new_storage(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end {
                <A0 as Destroy>::destroy(p);
                p = p.add(1);
            }
            (*this).end = new_end;
        } else {
            Self::clear_2(this);
            Self::ensure_capacity_4(this, new_size);
            let new_end = (*this).data.add(new_size);
            let mut p = (*this).data;
            while p < new_end {
                Self::emplace_at_ptr::<*const A0>(this, p, value);
                p = p.add(1);
            }
            (*this).end = new_end;
        }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end = (*this).data; }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn clear_2(this: *mut Self)
    where
        A0: Destroy,
    {
        let mut p = (*this).data;
        while p < (*this).end {
            <A0 as Destroy>::destroy(p);
            p = p.add(1);
        }
        (*this).end = (*this).data;
    }

    #[inline]
    pub unsafe fn reserve_4(this: *mut Self, new_cap: usize)
    where
        Self: MoveToNewStorage<A0>,
        A0: Destroy,
    {
        Self::ensure_capacity_4(this, new_cap);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut A0 { (*this).data }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn at_const(this: *const Self, pos: usize) -> *const A0 { (*this).data.add(pos) }

    #[inline]
    pub unsafe fn index_const(this: *const Self, pos: usize) -> *const A0 { Self::at_const(this, pos) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut A0 { (*this).end.sub(1) }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const A0 { (*this).end.sub(1) }

    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut A0> {
        make_reverse_iterator::<*mut A0>(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut A0> {
        make_reverse_iterator::<*mut A0>(Self::begin(this))
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { (*this).end = (*this).end.sub(1); }

    #[inline]
    pub unsafe fn emplace_back_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
        args_3: *mut V,
        args_4: *mut W,
    ) -> *mut A0
    where
        A0: code_generator::New<T, U, V, W>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <A0 as code_generator::New<T, U, V, W>>::new(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const A0, first: *mut A0, last: *mut A0) -> *mut A0
    where
        Self: MoveToNewStorage<A0> + MovingOverwrite<A0> + CopyingOverwrite<A0> + EmplaceAt<A0, *const A0>,
        A0: Destroy,
    {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_ptr(this, pos, count, &raw mut assignable);
        Self::copying_overwrite_with_src_end(this, position, first, first.add(assignable));
        Self::copy_to_new_storage_src(this, position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn insert_ptr_2(this: *mut Self, pos: *const A0, first: *mut A0, last: *mut A0) -> *mut A0 {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion(this, pos, count, &raw mut assignable);
        mem_copy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<A0>()));
        position
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_ptr_ptr(this: *mut Self, pos: *const A0, count: usize, value: *const A0) -> *mut A0
    where
        Self: MoveToNewStorage<A0> + MovingOverwrite<A0> + CopyingOverwrite<A0>,
        A0: Destroy + ConstructCopy<*const A0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_ptr(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            <Self as CopyingOverwrite<A0>>::copying_overwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::emplace_at_ptr::<*const A0>(this, dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const A0) -> *mut A0
    where
        Self: Erase<A0>,
    {
        if pos == Self::end(this) as *const A0 {
            return pos as *mut A0;
        }
        <Self as Erase<A0>>::erase(this, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_with_last(this: *mut Self, first: *const A0, last: *const A0) -> *mut A0
    where
        Self: Erase<A0>,
    {
        if first == last {
            return first as *mut A0;
        }
        <Self as Erase<A0>>::erase(this, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_2(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_2(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_4(this: *mut Self, minimum: usize)
    where
        Self: MoveToNewStorage<A0>,
        A0: Destroy,
    {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_4(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage(this: *mut Self, dst: *mut A0, src: *const A0)
    where
        Self: EmplaceAt<A0, *const A0>,
    {
        <Self as EmplaceAt<A0, *const A0>>::emplace_at(this, dst, src);
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn move_to_new_storage_3(this: *mut Self, dst: *mut A0, src: *mut A0)
    where
        Self: EmplaceAt<A0, *const A0>,
    {
        Self::copy_to_new_storage(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage(this: *mut Self, dst: *mut A0, src: *mut A0)
    where
        Self: EmplaceAt<A0, *mut A0>,
    {
        <Self as EmplaceAt<A0, *mut A0>>::emplace_at(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn copying_overwrite(this: *mut Self, dst: *mut A0, src: *const A0) { *dst = *src; }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn copying_overwrite_ptr(this: *mut Self, dst: *mut A0, src: *const A0)
    where
        A0: Destroy,
        Self: EmplaceAt<A0, *const A0>,
    {
        <A0 as Destroy>::destroy(dst);
        Self::copy_to_new_storage(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn moving_overwrite(this: *mut Self, dst: *mut A0, src: *mut A0)
    where
        A0: modules_fuzztest::AssignMove<*mut A0, (), ()>,
    {
        <A0 as modules_fuzztest::AssignMove<*mut A0, (), ()>>::assign_move(dst, src);
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn moving_overwrite_2(this: *mut Self, dst: *mut A0, src: *mut A0)
    where
        Self: CopyingOverwrite<A0>,
    {
        <Self as CopyingOverwrite<A0>>::copying_overwrite(this, dst, src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src(this: *mut Self, mut dst: *mut A0, mut src: *const A0, src_end: *const A0)
    where
        Self: EmplaceAt<A0, *const A0>,
    {
        while src < src_end {
            Self::copy_to_new_storage(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_2(this: *mut Self, dst: *mut A0, src: *mut A0, src_end: *const A0) {
        mem_copy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            rt::ptr_diff(src_end, src) as usize * size_of::<A0>(),
        );
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_ptr_2(
        this: *mut Self,
        mut dst: *mut A0,
        mut src: *mut A0,
        src_end: *const A0,
    ) where
        Self: MoveToNewStorage<A0>,
        A0: Destroy,
    {
        while (src as *const A0) < src_end {
            <Self as MoveToNewStorage<A0>>::move_to_new_storage(this, dst, src);
            <A0 as Destroy>::destroy(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn copying_overwrite_with_src_end(
        this: *mut Self,
        mut dst: *mut A0,
        mut src: *const A0,
        src_end: *const A0,
    ) where
        Self: CopyingOverwrite<A0>,
    {
        while src < src_end {
            <Self as CopyingOverwrite<A0>>::copying_overwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn moving_overwrite_with_src_end_2(
        this: *mut Self,
        mut dst: *mut A0,
        mut src: *mut A0,
        src_end: *const A0,
    ) where
        Self: MovingOverwrite<A0>,
    {
        while (src as *const A0) < src_end {
            <Self as MovingOverwrite<A0>>::moving_overwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn moving_overwrite_with_src_end(this: *mut Self, dst: *mut A0, src: *mut A0, src_end: *const A0) {
        mem_move(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<A0>()),
        );
    }

    #[inline(never)]
    pub unsafe fn grow_2(this: *mut Self, minimum: usize) {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array_2::<A0>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end_2(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }

    #[inline(never)]
    pub unsafe fn grow_4(this: *mut Self, minimum: usize)
    where
        Self: MoveToNewStorage<A0>,
        A0: Destroy,
    {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<A0>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end_ptr_2(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_2(
        this: *mut Self,
        pos: *const A0,
        count: usize,
        assignable: *mut usize,
    ) -> *mut A0 {
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array_2::<A0>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end_2(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end_2(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut A0,
                    old_end,
                );
            }
            (*this).capacity = (*this).data.add(new_capacity);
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
                rt::memmove(pos.add(count) as *mut rt::c_void, pos as *const rt::c_void, to_shift * size_of::<A0>());
            }
            (*this).end = (*this).end.add(count);
            return (*this).data.add(index);
        }
        (*this).data.add(index)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn prepare_for_insertion_ptr(
        this: *mut Self,
        pos: *const A0,
        count: usize,
        assignable: *mut usize,
    ) -> *mut A0
    where
        Self: MoveToNewStorage<A0> + MovingOverwrite<A0>,
        A0: Destroy,
    {
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<A0>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end_ptr_2(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end_ptr_2(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut A0,
                    old_end,
                );
            }
            (*this).capacity = (*this).data.add(new_capacity);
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
            let mut dst = (*this).end.add(count);
            let mut src = (*this).end;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                <Self as MoveToNewStorage<A0>>::move_to_new_storage(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            while src as *const A0 > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                <Self as MovingOverwrite<A0>>::moving_overwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end = (*this).end.add(count);
        }
        (*this).data.add(index)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn erase_with_count_2(this: *mut Self, first: *const A0, count: usize) -> *mut A0
    where
        Self: MovingOverwrite<A0>,
        A0: Destroy,
    {
        let position = first as *mut A0;
        Self::moving_overwrite_with_src_end_2(this, position, position.add(count), Self::end(this));
        let old_end = Self::end(this);
        (*this).end = (*this).end.offset((count as isize).wrapping_neg());
        let mut p = (*this).end;
        while p < old_end {
            <A0 as Destroy>::destroy(p);
            p = p.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase_with_count(this: *mut Self, first: *const A0, count: usize) -> *mut A0 {
        let position = first as *mut A0;
        Self::moving_overwrite_with_src_end(this, position, position.add(count), Self::end(this));
        (*this).end = (*this).end.offset((count as isize).wrapping_neg());
        position
    }

    #[inline]
    pub unsafe fn emplace_at_ptr<T: Copy>(this: *mut Self, target: *mut A0, other: T)
    where
        A0: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <A0 as ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(target, other);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ZoneVector<*mut T> {
    #[inline]
    pub unsafe fn with_size_usize_zone(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<*mut T>(zone, size) } else { std::ptr::null_mut::<*mut T>() },
            end: std::ptr::null_mut::<*mut T>(),
            capacity: std::ptr::null_mut::<*mut T>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, std::ptr::null_mut::<T>());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, std::ptr::null_mut::<T>());
            p = p.add(1);
        }
        (*this).end = new_end;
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

#[cfg(feature = "v8")]
impl<T: Copy> ZoneVector<*const T> {
    #[inline]
    pub unsafe fn resize_usize(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, std::ptr::null::<T>());
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> ZoneVector<pair<T, U>> {
    #[inline]
    pub unsafe fn reserve_2(this: *mut Self, new_cap: usize) { Self::ensure_capacity_3(this, new_cap); }

    #[inline]
    pub unsafe fn emplace_back_ptr_ref(this: *mut Self, args: *mut T, args_2: *mut U) -> *mut pair<T, U> {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::<T, U>::with_u1(*args, *args_2));
        ptr
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_3(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_3(this, minimum);
    }
}

#[cfg(feature = "v8")]
impl ZoneVectorOperation {
    #[inline]
    pub unsafe fn emplace_back_demanded_bytes(
        this: *mut Self,
        args: *mut *const Simd128ShuffleOp,
        args_2: *mut DemandedBytes,
    ) -> *mut pair<*const Operation, DemandedBytes> {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::<*const Operation, DemandedBytes>::with_u1_demanded_bytes(*args, *args_2));
        ptr
    }
}

#[cfg(feature = "v8")]
impl ZoneVector<FrameTranslationBuilderInstruction> {
    #[inline]
    pub unsafe fn emplace_back_signed_operand_ref<T: Copy, U: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut T,
        args_5: *mut U,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: New_2<T, U>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(
            ptr,
            <FrameTranslationBuilderInstruction as New_2<T, U>>::new(*args, *args_2, *args_3, *args_4, *args_5),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_signed_operand_unsigned_operand<T: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut T,
        args_4: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: New_3<T>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <FrameTranslationBuilderInstruction as New_3<T>>::new(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref_ref<T: Copy, U: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut T,
        args_3: *mut U,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: frame_translation_builder::New<T, U>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(
            ptr,
            <FrameTranslationBuilderInstruction as frame_translation_builder::New<T, U>>::new(*args, *args_2, *args_3),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref_translation_opcode<T: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut T,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: New_4<T>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <FrameTranslationBuilderInstruction as New_4<T>>::new(*args, *args_2));
        ptr
    }
}

#[cfg(feature = "v8")]
impl ZoneVector<TypeDefinition> {
    #[inline]
    pub unsafe fn emplace_back_module_type_index<T: Copy>(
        this: *mut Self,
        args: *mut *mut T,
        args_2: *mut ModuleTypeIndex,
        args_3: *mut bool,
        args_4: *mut StrongAlias<SharedFlagTag, bool>,
    ) -> *mut TypeDefinition
    where
        TypeDefinition: wasm_module::New<T>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <TypeDefinition as wasm_module::New<T>>::new(*args, *args_2, *args_3, *args_4));
        ptr
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ZoneVector<pair<T, T>> {
    #[inline(always)]
    pub unsafe fn copying_overwrite_pair_ptr(this: *mut Self, dst: *mut pair<T, T>, src: *const pair<T, T>) {
        pair::<T, T>::assign(dst, src);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> ZoneVector<pair<T, OpIndex>> {
    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_pair_ptr(
        this: *mut Self,
        mut dst: *mut pair<T, OpIndex>,
        mut src: *const pair<T, OpIndex>,
        src_end: *const pair<T, OpIndex>,
    ) {
        while src < src_end {
            Self::copy_to_new_storage_2(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

#[cfg(feature = "v8")]
impl<A0: Copy> rt::Destroy for ZoneVector<A0>
where
    A0: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<A0>) { ZoneVector::<A0>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> modules_fuzztest::New<*mut Zone, false, (), (), (), false> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { ZoneVector::<T>::new(zone) }
}

#[cfg(feature = "v8")]
impl<T: Copy> address_region::New<initializer_list<T>, *mut Zone> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn new(list: initializer_list<T>, zone: *mut Zone) -> Self { ZoneVector::<T>::with_list(list, zone) }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructCopy<*const ZoneVector<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for ZoneVector<T>
where
    Self: Assign,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) { ZoneVector::<T>::construct_copy(this, other) }
}

#[cfg(feature = "v8")]
impl<T: Copy> ConstructCopy<*mut ZoneVector<T>, 0, (), (), (), (), (), (), (), (), (), (), 0> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { ZoneVector::<T>::construct_move(this, other) }
}

#[cfg(feature = "v8")]
impl<A0: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for ZoneVector<A0>
where
    A0: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ZoneVector::<A0>::destroy(this) }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<*const CompilationDependency> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<*const CompilationDependency>::assign_zone_vector(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign for ZoneVector<Trivial> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<Trivial>::assign_zone_vector(this, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Assign for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<*mut T>::assign_zone_vector(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<MapRef> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<MapRef>::assign_zone_vector(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<OptionalRef<ObjectRef>> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<OptionalRef<ObjectRef>>::assign_zone_vector(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<ElidedStringPart> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<ElidedStringPart>::assign_zone_vector(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVectorVariable {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVectorVariable::assign_zone_vector_variable(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<u8> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<u8>::assign_zone_vector_u8(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<CopyAssignable>::assign_zone_vector_copy_assignable(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<MoveAssignable>::assign_zone_vector_zone_vector(this, other)
    }
}

#[cfg(feature = "unittests")]
impl Assign for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<NotAssignable>::assign_zone_vector_zone_vector(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<ZoneVector<MapRef>> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<ZoneVector<MapRef>>::assign_zone_vector_zone_vector_2(this, other)
    }
}

#[cfg(feature = "v8")]
impl Assign for ZoneVector<PropertyAccessInfo> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        ZoneVector::<PropertyAccessInfo>::assign_zone_vector_zone_vector_2(this, other)
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignMove for ZoneVector<T> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { ZoneVector::<T>::assign_move(this, other) }
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, new_size: usize);
}

#[cfg(feature = "v8")]
impl<T: Copy> Resize for ZoneVector<*const T> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<*const T>::resize_usize(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<i32> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<i32>::resize_i32(this, new_size) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Resize for ZoneVector<optional<T>> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<optional<T>>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<Handle<Object>> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<Handle<Object>>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<InstructionOperand> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        ZoneVector::<InstructionOperand>::resize_usize_3(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<RepresentationSelectorNodeInfo> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        ZoneVector::<RepresentationSelectorNodeInfo>::resize_usize_3(this, new_size)
    }
}

#[cfg(feature = "unittests")]
impl Resize for ZoneVector<RpoNumber> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<RpoNumber>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<PerNodeData> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<PerNodeData>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<BlockIndex> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<BlockIndex>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<OpIndex> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<OpIndex>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<MaybeSnapshot<*const ValueNode>> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        ZoneVector::<MaybeSnapshot<*const ValueNode>>::resize_usize_3(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<V<Any>> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<V<Any>>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<BytecodeLabel> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<BytecodeLabel>::resize_usize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<SourcePosition> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        ZoneVector::<SourcePosition>::resize_source_position(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl Resize for ZoneVector<Type> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<Type>::resize_type(this, new_size) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Size for ZoneVector<T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { ZoneVector::<T>::size(this) }
}

pub trait Empty: Sized {
    unsafe fn empty(this: *const Self) -> bool;
}

#[cfg(feature = "v8")]
impl<T: Copy> Empty for ZoneVector<T> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { ZoneVector::<T>::empty(this) }
}

#[cfg(feature = "v8")]
impl<A0: Copy> Data<*mut ZoneVector<A0>, *mut A0> for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut A0 { ZoneVector::<A0>::data(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Data<*const ZoneVector<T>, *const T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const T { ZoneVector::<T>::data_const(this) }
}

pub trait Front<_Tp>: Sized {
    unsafe fn front(this: *const Self) -> *const _Tp;
}

#[cfg(feature = "v8")]
impl<T: Copy> Front<T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn front(this: *const Self) -> *const T { ZoneVector::<T>::front_const(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Begin<*mut ZoneVector<T>, *mut T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> *mut T { ZoneVector::<T>::begin(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Begin<*const ZoneVector<T>, *const T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *const T { ZoneVector::<T>::begin_const(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> End<*mut ZoneVector<T>, *mut T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> *mut T { ZoneVector::<T>::end(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> End<*const ZoneVector<T>, *const T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { ZoneVector::<T>::end_const(this) }
}

#[cfg(feature = "v8")]
impl<A0: Copy> Rbegin<*mut A0> for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut A0> { ZoneVector::<A0>::rbegin(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> iterator::Rbegin<*const *mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<*const *mut T> { ZoneVector::<*mut T>::rbegin_const(this) }
}

#[cfg(feature = "v8")]
impl<A0: Copy> Rend<*mut A0> for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut A0> { ZoneVector::<A0>::rend(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> iterator::Rend<*const *mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<*const *mut T> { ZoneVector::<*mut T>::rend_const(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> PushBack<*mut T, 0> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, value: *mut T) { ZoneVector::<T>::push_back_move(this, value) }
}

pub trait PopBack: Sized {
    unsafe fn pop_back(this: *mut Self);
}

#[cfg(feature = "v8")]
impl<A0: Copy> PopBack for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn pop_back(this: *mut Self) { ZoneVector::<A0>::pop_back(this) }
}

pub trait Insert<T>: Sized {
    unsafe fn insert(this: *mut Self, pos: *const T, count: usize, value: *const T) -> *mut T;
}

#[cfg(feature = "v8")]
impl Insert<bool> for ZoneVector<bool> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const bool, count: usize, value: *const bool) -> *mut bool {
        ZoneVector::<bool>::insert_ptr_bool(this, pos, count, value)
    }
}

#[cfg(feature = "unittests")]
impl Insert<i32> for ZoneVector<i32> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const i32, count: usize, value: *const i32) -> *mut i32 {
        ZoneVector::<i32>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "unittests")]
impl Insert<Trivial> for ZoneVector<Trivial> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const Trivial, count: usize, value: *const Trivial) -> *mut Trivial {
        ZoneVector::<Trivial>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Insert<*mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const *mut T, count: usize, value: *const *mut T) -> *mut *mut T {
        ZoneVector::<*mut T>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<StateValueDescriptor> for ZoneVector<StateValueDescriptor> {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        pos: *const StateValueDescriptor,
        count: usize,
        value: *const StateValueDescriptor,
    ) -> *mut StateValueDescriptor {
        ZoneVector::<StateValueDescriptor>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<UseInterval> for ZoneVector<UseInterval> {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        pos: *const UseInterval,
        count: usize,
        value: *const UseInterval,
    ) -> *mut UseInterval {
        ZoneVector::<UseInterval>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<MapMaskAndOr> for ZoneVector<MapMaskAndOr> {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        pos: *const MapMaskAndOr,
        count: usize,
        value: *const MapMaskAndOr,
    ) -> *mut MapMaskAndOr {
        ZoneVector::<MapMaskAndOr>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<OpIndex> for ZoneVector<OpIndex> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const OpIndex, count: usize, value: *const OpIndex) -> *mut OpIndex {
        ZoneVector::<OpIndex>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<StoreObservability> for ZoneVector<StoreObservability> {
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        pos: *const StoreObservability,
        count: usize,
        value: *const StoreObservability,
    ) -> *mut StoreObservability {
        ZoneVector::<StoreObservability>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<Type> for ZoneVector<Type> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const Type, count: usize, value: *const Type) -> *mut Type {
        ZoneVector::<Type>::insert_ptr_3(this, pos, count, value)
    }
}

#[cfg(feature = "v8")]
impl Insert<ValueType> for ZoneVector<ValueType> {
    #[inline(always)]
    unsafe fn insert(this: *mut Self, pos: *const ValueType, count: usize, value: *const ValueType) -> *mut ValueType {
        ZoneVector::<ValueType>::insert_ptr_3(this, pos, count, value)
    }
}

pub trait MoveToNewStorage<T>: Sized {
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut T, src: *mut T);
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MoveToNewStorage<pair<T, U>> for ZoneVector<pair<T, U>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut pair<T, U>, src: *mut pair<T, U>) {
        ZoneVector::<pair<T, U>>::move_to_new_storage_2(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<DeoptimizationEntry> for ZoneVector<DeoptimizationEntry> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut DeoptimizationEntry, src: *mut DeoptimizationEntry) {
        ZoneVector::<DeoptimizationEntry>::move_to_new_storage_2(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl MoveToNewStorage<CopyAssignable> for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut CopyAssignable, src: *mut CopyAssignable) {
        ZoneVector::<CopyAssignable>::move_to_new_storage_3(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl MoveToNewStorage<NotAssignable> for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) {
        ZoneVector::<NotAssignable>::move_to_new_storage_3(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl MoveToNewStorage<MoveAssignable> for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut MoveAssignable, src: *mut MoveAssignable) {
        ZoneVector::<MoveAssignable>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> MoveToNewStorage<ZoneVector<T>> for ZoneVector<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut ZoneVector<T>, src: *mut ZoneVector<T>) {
        ZoneVector::<ZoneVector<T>>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<ElementAccessInfo> for ZoneVector<ElementAccessInfo> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut ElementAccessInfo, src: *mut ElementAccessInfo) {
        ZoneVector::<ElementAccessInfo>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<LoopInfo> for ZoneVector<LoopInfo> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut LoopInfo, src: *mut LoopInfo) {
        ZoneVector::<LoopInfo>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<LoopTreeLoop> for ZoneVector<LoopTreeLoop> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut LoopTreeLoop, src: *mut LoopTreeLoop) {
        ZoneVector::<LoopTreeLoop>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<PropertyAccessInfo> for ZoneVector<PropertyAccessInfo> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut PropertyAccessInfo, src: *mut PropertyAccessInfo) {
        ZoneVector::<PropertyAccessInfo>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<TurboshaftSpecialRPONumbererLoopInfo> for ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        this: *mut Self,
        dst: *mut TurboshaftSpecialRPONumbererLoopInfo,
        src: *mut TurboshaftSpecialRPONumbererLoopInfo,
    ) {
        ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>
    for ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>
{
    #[inline(always)]
    unsafe fn move_to_new_storage(
        this: *mut Self,
        dst: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
        src: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
    ) {
        ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<WasmModuleBuilderWasmDataSegment> for ZoneVector<WasmModuleBuilderWasmDataSegment> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        this: *mut Self,
        dst: *mut WasmModuleBuilderWasmDataSegment,
        src: *mut WasmModuleBuilderWasmDataSegment,
    ) {
        ZoneVector::<WasmModuleBuilderWasmDataSegment>::move_to_new_storage(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl MoveToNewStorage<WasmModuleBuilderWasmElemSegment> for ZoneVector<WasmModuleBuilderWasmElemSegment> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        this: *mut Self,
        dst: *mut WasmModuleBuilderWasmElemSegment,
        src: *mut WasmModuleBuilderWasmElemSegment,
    ) {
        ZoneVector::<WasmModuleBuilderWasmElemSegment>::move_to_new_storage(this, dst, src)
    }
}

pub trait CopyingOverwrite<A0>: Sized {
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut A0, src: *const A0);
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<bool> for ZoneVector<bool> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut bool, src: *const bool) {
        ZoneVector::<bool>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<i32> for ZoneVector<i32> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut i32, src: *const i32) {
        ZoneVector::<i32>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl CopyingOverwrite<CopyAssignable> for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut CopyAssignable, src: *const CopyAssignable) {
        ZoneVector::<CopyAssignable>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl CopyingOverwrite<Trivial> for ZoneVector<Trivial> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut Trivial, src: *const Trivial) {
        ZoneVector::<Trivial>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CopyingOverwrite<*mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut *mut T, src: *const *mut T) {
        ZoneVector::<*mut T>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<RpoNumber> for ZoneVector<RpoNumber> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut RpoNumber, src: *const RpoNumber) {
        ZoneVector::<RpoNumber>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<StateValueDescriptor> for ZoneVector<StateValueDescriptor> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut StateValueDescriptor, src: *const StateValueDescriptor) {
        ZoneVector::<StateValueDescriptor>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<TurbolizerInstructionStartInfo> for ZoneVector<TurbolizerInstructionStartInfo> {
    #[inline(always)]
    unsafe fn copying_overwrite(
        this: *mut Self,
        dst: *mut TurbolizerInstructionStartInfo,
        src: *const TurbolizerInstructionStartInfo,
    ) {
        ZoneVector::<TurbolizerInstructionStartInfo>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<UseInterval> for ZoneVector<UseInterval> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut UseInterval, src: *const UseInterval) {
        ZoneVector::<UseInterval>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<MapMaskAndOr> for ZoneVector<MapMaskAndOr> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut MapMaskAndOr, src: *const MapMaskAndOr) {
        ZoneVector::<MapMaskAndOr>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<OpIndex> for ZoneVector<OpIndex> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut OpIndex, src: *const OpIndex) {
        ZoneVector::<OpIndex>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<StoreObservability> for ZoneVector<StoreObservability> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut StoreObservability, src: *const StoreObservability) {
        ZoneVector::<StoreObservability>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<Type> for ZoneVector<Type> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut Type, src: *const Type) {
        ZoneVector::<Type>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl CopyingOverwrite<ValueType> for ZoneVector<ValueType> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut ValueType, src: *const ValueType) {
        ZoneVector::<ValueType>::copying_overwrite(this, dst, src)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> CopyingOverwrite<pair<T, T>> for ZoneVector<pair<T, T>> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut pair<T, T>, src: *const pair<T, T>) {
        ZoneVector::<pair<T, T>>::copying_overwrite_pair_ptr(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl CopyingOverwrite<MoveAssignable> for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut MoveAssignable, src: *const MoveAssignable) {
        ZoneVector::<MoveAssignable>::copying_overwrite_ptr(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl CopyingOverwrite<NotAssignable> for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut NotAssignable, src: *const NotAssignable) {
        ZoneVector::<NotAssignable>::copying_overwrite_ptr(this, dst, src)
    }
}

pub trait MovingOverwrite<A0>: Sized {
    unsafe fn moving_overwrite(this: *mut Self, dst: *mut A0, src: *mut A0);
}

#[cfg(feature = "v8")]
impl MovingOverwrite<pair<OpIndex, OpIndex>> for ZoneVectorOpIndexPairOpIndex {
    #[inline(always)]
    unsafe fn moving_overwrite(this: *mut Self, dst: *mut pair<OpIndex, OpIndex>, src: *mut pair<OpIndex, OpIndex>) {
        ZoneVectorOpIndexPairOpIndex::moving_overwrite(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl MovingOverwrite<MoveAssignable> for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn moving_overwrite(this: *mut Self, dst: *mut MoveAssignable, src: *mut MoveAssignable) {
        ZoneVector::<MoveAssignable>::moving_overwrite(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl MovingOverwrite<CopyAssignable> for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn moving_overwrite(this: *mut Self, dst: *mut CopyAssignable, src: *mut CopyAssignable) {
        ZoneVector::<CopyAssignable>::moving_overwrite_2(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
impl MovingOverwrite<NotAssignable> for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn moving_overwrite(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) {
        ZoneVector::<NotAssignable>::moving_overwrite_2(this, dst, src)
    }
}

pub trait Erase<A0>: Sized {
    unsafe fn erase(this: *mut Self, first: *const A0, count: usize) -> *mut A0;
}

#[cfg(feature = "unittests")]
impl Erase<CopyAssignable> for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const CopyAssignable, count: usize) -> *mut CopyAssignable {
        ZoneVector::<CopyAssignable>::erase_with_count_2(this, first, count)
    }
}

#[cfg(feature = "unittests")]
impl Erase<MoveAssignable> for ZoneVector<MoveAssignable> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const MoveAssignable, count: usize) -> *mut MoveAssignable {
        ZoneVector::<MoveAssignable>::erase_with_count_2(this, first, count)
    }
}

#[cfg(feature = "unittests")]
impl Erase<NotAssignable> for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const NotAssignable, count: usize) -> *mut NotAssignable {
        ZoneVector::<NotAssignable>::erase_with_count_2(this, first, count)
    }
}

#[cfg(feature = "unittests")]
impl Erase<Trivial> for ZoneVector<Trivial> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const Trivial, count: usize) -> *mut Trivial {
        ZoneVector::<Trivial>::erase_with_count(this, first, count)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Erase<*mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const *mut T, count: usize) -> *mut *mut T {
        ZoneVector::<*mut T>::erase_with_count(this, first, count)
    }
}

#[cfg(feature = "v8")]
impl Erase<MapRef> for ZoneVector<MapRef> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const MapRef, count: usize) -> *mut MapRef {
        ZoneVector::<MapRef>::erase_with_count(this, first, count)
    }
}

pub trait EmplaceAt<T, U>: Sized {
    unsafe fn emplace_at(this: *mut Self, target: *mut T, p1: U);
}

#[cfg(feature = "unittests")]
impl EmplaceAt<CopyAssignable, *const CopyAssignable> for ZoneVector<CopyAssignable> {
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut CopyAssignable, other: *const CopyAssignable) {
        ZoneVector::<CopyAssignable>::emplace_at_ptr::<*const CopyAssignable>(this, target, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> EmplaceAt<MoveAssignable, T> for ZoneVector<MoveAssignable>
where
    MoveAssignable: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut MoveAssignable, other: T) {
        ZoneVector::<MoveAssignable>::emplace_at_ptr::<T>(this, target, other)
    }
}

#[cfg(feature = "unittests")]
impl EmplaceAt<NotAssignable, *const NotAssignable> for ZoneVector<NotAssignable> {
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut NotAssignable, other: *const NotAssignable) {
        ZoneVector::<NotAssignable>::emplace_at_ptr::<*const NotAssignable>(this, target, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EmplaceAt<ZoneVector<T>, U> for ZoneVector<ZoneVector<T>>
where
    ZoneVector<T>: ConstructCopy<U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut ZoneVector<T>, other: U) {
        ZoneVector::<ZoneVector<T>>::emplace_at_ptr::<U>(this, target, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceAt<ElementAccessInfo, T> for ZoneVector<ElementAccessInfo>
where
    ElementAccessInfo: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut ElementAccessInfo, p1: T) {
        ZoneVector::<ElementAccessInfo>::emplace_at_ptr_2::<T>(this, target, p1)
    }
}

#[cfg(feature = "v8")]
impl EmplaceAt<LoopInfo, *mut LoopInfo> for ZoneVector<LoopInfo> {
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut LoopInfo, p1: *mut LoopInfo) {
        ZoneVector::<LoopInfo>::emplace_at_ptr_2::<*mut LoopInfo>(this, target, p1)
    }
}

#[cfg(feature = "v8")]
impl EmplaceAt<LoopTreeLoop, *mut LoopTreeLoop> for ZoneVector<LoopTreeLoop> {
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut LoopTreeLoop, p1: *mut LoopTreeLoop) {
        ZoneVector::<LoopTreeLoop>::emplace_at_ptr_2::<*mut LoopTreeLoop>(this, target, p1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceAt<PropertyAccessInfo, T> for ZoneVector<PropertyAccessInfo>
where
    PropertyAccessInfo: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut PropertyAccessInfo, p1: T) {
        ZoneVector::<PropertyAccessInfo>::emplace_at_ptr_2::<T>(this, target, p1)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceAt<TurboshaftSpecialRPONumbererLoopInfo, T> for ZoneVector<TurboshaftSpecialRPONumbererLoopInfo>
where
    TurboshaftSpecialRPONumbererLoopInfo: ConstructCopy<T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut TurboshaftSpecialRPONumbererLoopInfo, p1: T) {
        ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::emplace_at_ptr_2::<T>(this, target, p1)
    }
}

#[cfg(feature = "v8")]
impl EmplaceAt<TurboshaftSpecialRPONumbererSpecialRPOStackFrame, *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame>
    for ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        target: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
        p1: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
    ) {
        ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::emplace_at_ptr_2::<
            *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
        >(this, target, p1)
    }
}

#[cfg(feature = "v8")]
impl EmplaceAt<WasmModuleBuilderWasmDataSegment, *mut WasmModuleBuilderWasmDataSegment>
    for ZoneVector<WasmModuleBuilderWasmDataSegment>
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        target: *mut WasmModuleBuilderWasmDataSegment,
        p1: *mut WasmModuleBuilderWasmDataSegment,
    ) {
        ZoneVector::<WasmModuleBuilderWasmDataSegment>::emplace_at_ptr_2::<*mut WasmModuleBuilderWasmDataSegment>(
            this, target, p1,
        )
    }
}

#[cfg(feature = "v8")]
impl EmplaceAt<WasmModuleBuilderWasmElemSegment, *mut WasmModuleBuilderWasmElemSegment>
    for ZoneVector<WasmModuleBuilderWasmElemSegment>
{
    #[inline(always)]
    unsafe fn emplace_at(
        this: *mut Self,
        target: *mut WasmModuleBuilderWasmElemSegment,
        p1: *mut WasmModuleBuilderWasmElemSegment,
    ) {
        ZoneVector::<WasmModuleBuilderWasmElemSegment>::emplace_at_ptr_2::<*mut WasmModuleBuilderWasmElemSegment>(
            this, target, p1,
        )
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet<T, GetIntrusiveSetIndex> {
    pub base: IntrusiveSet<T, GetIntrusiveSetIndex>,
}

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable =
    ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<AssertTypesReducer>>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_2 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<BlockInstrumentationReducer>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_3 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_4 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_5 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
    >,
>;

#[cfg(feature = "builtins")]
pub type ZoneIntrusiveSetVariable_6 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerBytecodeHandlerReducer>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_7 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorGraphVisitor>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_8 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerGraphVisitorReschedulingReducer>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_9 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_10 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_11 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducerVariableReducer>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_12 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_13 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_14 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<IfElseCascadeToSwitchReducer>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_15 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_16 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LateEscapeAnalysisReducerStackBottom>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_17 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_18 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_19 =
    ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<LoopOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_20 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerAssembler>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_21 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopPeelingReducerStackBottom>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_22 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_23 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_24 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_25 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerBranchEliminationReducer>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_26 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
    >,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_27 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MachineOptimizationReducerMemoryOptimizationReducer>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_28 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<MaglevAssertTypesReducer>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_29 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_30 = ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_31 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>,
    >,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_32 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<TypedOptimizationsReducer>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_33 =
    ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmInJSInliningReducer>>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_34 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
    >,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_35 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_36 = ZoneIntrusiveSet<
    SnapshotTableKeyVariableData,
    VariableReducerGetActiveLoopVariablesIndex<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_37 =
    ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmRevecReducer>>;

#[cfg(feature = "v8")]
pub type ZoneIntrusiveSetVariable_38 =
    ZoneIntrusiveSet<SnapshotTableKeyVariableData, VariableReducerGetActiveLoopVariablesIndex<WasmShuffleReducer>>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    ZoneIntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, index_functor: GetIntrusiveSetIndex) {
        IntrusiveSet::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>::construct(
            this as *mut IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>,
            &mut ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::new(zone),
            index_functor,
        );
    }
}

/// A wrapper subclass for std::deque to make it easy to construct one
/// that uses a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneDeque<T> {
    pub base: DequeRecyclingZoneAllocator<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> ZoneDeque<T> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: rt::room::<DequeRecyclingZoneAllocator<T>>() };
        DequeRecyclingZoneAllocator::<T>::construct_move(
            &raw mut this as *mut DequeRecyclingZoneAllocator<T>,
            p1 as *mut DequeRecyclingZoneAllocator<T>,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        DequeRecyclingZoneAllocator::<T>::destroy::<N, M>(this as *mut DequeRecyclingZoneAllocator<T>);
    }

    /// Constructs an empty deque.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room::<DequeRecyclingZoneAllocator<T>>() };
        DequeRecyclingZoneAllocator::<T>::construct(
            &raw mut this as *mut DequeRecyclingZoneAllocator<T>,
            RecyclingZoneAllocator::<T>::new(zone),
        );
        this
    }
}

pub trait NewMove: Sized {
    unsafe fn new_move(p1: *mut Self) -> Self;
}

#[cfg(feature = "v8")]
pub type ZoneDequePendingAssessment = ZoneDeque<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "unittests")]
pub type ZoneDequeSnapshotData = ZoneDeque<SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneDequeSnapshotData_2 = ZoneDeque<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeSnapshotData_3 = ZoneDeque<SnapshotTableSnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeSnapshotData_4 = ZoneDeque<SnapshotTableSnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeSnapshotData_5 =
    ZoneDeque<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeSnapshotData_6 =
    ZoneDeque<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeSnapshotData_7 = ZoneDeque<SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type ZoneDequeBool = ZoneDeque<SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneDequeI32 = ZoneDeque<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeOpIndexKeyData = ZoneDeque<SnapshotTableEntry<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeOpIndexVariableData = ZoneDeque<SnapshotTableEntry<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeOpIndexKeyData_2 = ZoneDeque<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeStoreObservability = ZoneDeque<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type ZoneDequeValueNode = ZoneDeque<SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
impl<T: Copy> NewMove for ZoneDeque<T> {
    #[inline(always)]
    unsafe fn new_move(p1: *mut Self) -> Self { ZoneDeque::<T>::new_move(p1) }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize, const M: isize> modules_fuzztest::Destroy<(), (), (), N, M, 0> for ZoneDeque<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ZoneDeque::<T>::destroy::<N, M>(this) }
}

/// A wrapper subclass for std::list to make it easy to construct one
/// that uses a zone allocator.
/// TODO(all): This should be renamed to ZoneList once we got rid of our own
/// home-grown ZoneList that actually is a ZoneVector.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLinkedList<T> {
    pub base: list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "v8")]
impl<T: Copy> ZoneLinkedList<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        list_2::<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>::destroy(
            this as *mut list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
        );
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        list_2::<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>::construct(
            this as *mut list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
            ZoneAllocator::<T>::new(zone),
        );
    }
}

/// A wrapper subclass for std::forward_list to make it easy to construct one
/// that uses a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneForwardList<T> {
    pub base: forward_list<T, ZoneAllocator<T>, __forward_list_base<T>>,
}

#[cfg(feature = "v8")]
impl<const N: i32> ZoneForwardList<Handle<ModuleInState<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        forward_list::<
            Handle<ModuleInState<SourceTextModule, N>>,
            ZoneAllocator<Handle<ModuleInState<SourceTextModule, N>>>,
            __forward_list_base<Handle<ModuleInState<SourceTextModule, N>>>,
        >::destroy(
            this as *mut forward_list<
                Handle<ModuleInState<SourceTextModule, N>>,
                ZoneAllocator<Handle<ModuleInState<SourceTextModule, N>>>,
                __forward_list_base<Handle<ModuleInState<SourceTextModule, N>>>,
            >,
        );
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: forward_list::<
                Handle<ModuleInState<SourceTextModule, N>>,
                ZoneAllocator<Handle<ModuleInState<SourceTextModule, N>>>,
                __forward_list_base<Handle<ModuleInState<SourceTextModule, N>>>,
            >::with_a(ZoneAllocator::<Handle<ModuleInState<SourceTextModule, N>>>::new(zone)),
        }
    }
}

#[cfg(feature = "v8")]
impl<const N: i32> rt::Destroy for ZoneForwardList<Handle<ModuleInState<SourceTextModule, N>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneForwardList<Handle<ModuleInState<SourceTextModule, N>>>) {
        ZoneForwardList::<Handle<ModuleInState<SourceTextModule, N>>>::destroy(this)
    }
}

/// A wrapper subclass for std::queue to make it easy to construct one
/// that uses a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneQueue<T> {
    pub base: queue<T, ZoneDeque<T>>,
}

#[cfg(feature = "v8")]
pub type ZoneQueuePendingAssessment = ZoneQueue<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
impl<T: Copy> ZoneQueue<T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        queue::<T, ZoneDeque<T>>::destroy_2::<N, M>(this as *mut queue<T, ZoneDeque<T>>);
    }

    /// Constructs an empty queue.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { queue::<T, ZoneDeque<T>>::with_c(&mut rt::scoped(ZoneDeque::<T>::new(zone)).0) } }
    }
}

/// A wrapper subclass for std::stack to make it easy to construct one that uses
/// a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStack<T> {
    pub base: stack<T, ZoneDeque<T>>,
}

#[cfg(feature = "v8")]
impl<T: Copy> ZoneStack<T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        stack::<T, ZoneDeque<T>>::destroy::<N, M>(this as *mut stack<T, ZoneDeque<T>>);
    }

    /// Constructs an empty stack.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { stack::<T, ZoneDeque<T>>::with_c(&mut rt::scoped(ZoneDeque::<T>::new(zone)).0) } }
    }
}

/// A wrapper subclass for std::set to make it easy to construct one that uses
/// a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneSet<K, Compare = less<K>, T = __tree_node<K, K>> {
    pub base: set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>,
    pub _of: std::marker::PhantomData<(K, Compare, T)>,
}

#[cfg(feature = "v8")]
pub type ZoneSetAstModuleRequest = ZoneSet<
    *const AstModuleRequest,
    ModuleRequestComparer,
    __tree_node<*const AstModuleRequest, *const AstModuleRequest>,
>;

#[cfg(feature = "v8")]
pub type ZoneSetBlock = ZoneSet<*const Block, BlockCmp, __tree_node<*const Block, *const Block>>;

#[cfg(feature = "v8")]
impl<K: Copy, Compare: Copy> ZoneSet<K, Compare, __tree_node<K, K>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        set::<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<__tree_node<K, K>>>>::destroy_3(this as *mut set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<__tree_node<K, K>>>>);
    }
}

#[cfg(feature = "v8")]
pub type ZoneSetI32 = ZoneSet<i32, less<i32>, __tree_node_2<i32>>;

#[cfg(feature = "v8")]
pub type ZoneSetValueNode = ZoneSet<tuple_2<*mut ValueNode, i32>>;

#[cfg(feature = "v8")]
pub type ZoneSetU32 = ZoneSet<u32, less<u32>, __tree_node_2<u32>>;

#[cfg(feature = "v8")]
impl<K: Copy> ZoneSet<K, less<K>, __tree_node_2<K>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        set::<K, less<K>, ZoneAllocator<K>, __tree_2<K, less<K>, ZoneAllocator<K>, ZoneAllocator<__tree_node_2<K>>>>::destroy_5(this as *mut set<K, less<K>, ZoneAllocator<K>, __tree_2<K, less<K>, ZoneAllocator<K>, ZoneAllocator<__tree_node_2<K>>>>);
    }
}

#[cfg(feature = "v8")]
pub type ZoneSetSourceTextModule =
    ZoneSet<Handle<SourceTextModule>, AsyncEvaluationOrdinalCompare, TreeNodeSourceTextModule>;

#[cfg(feature = "v8")]
pub type ZoneSetCodeAssemblerVariableImpl = ZoneSet<
    *mut CodeAssemblerVariableImpl,
    ImplComparator,
    __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
>;

#[cfg(feature = "v8")]
pub type ZoneSetInstructionOperand =
    ZoneSet<InstructionOperand, OperandAsKeyLess, __tree_node<InstructionOperand, InstructionOperand>>;

#[cfg(feature = "v8")]
pub type ZoneSetJSInliningHeuristicCandidate = ZoneSet<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
>;

#[cfg(feature = "v8")]
pub type ZoneSetNode = ZoneSet<*mut Node, less<*mut Node>, __tree_node<*mut Node, *mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneSetRpoNumber = ZoneSet<RpoNumber, less<RpoNumber>, __tree_node_2<RpoNumber>>;

#[cfg(feature = "v8")]
pub type ZoneSetOpIndex = ZoneSet<OpIndex, less<OpIndex>, __tree_node_2<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneSetStoreOp = ZoneSet<StoreLoadInfo<StoreOp>, StoreInfoCompare, TreeNodeStoreOp>;

#[cfg(feature = "v8")]
impl<K: Copy, Compare: Copy, T: Copy> ZoneSet<K, Compare, T> {
    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        set::<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>::construct_with_comp_comp(this as *mut set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>, rt::zeroed::<Compare>(), ZoneAllocator::<K>::new(zone));
    }
}

/// A wrapper subclass for std::map to make it easy to construct one that uses
/// a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMap<K, V, Compare = less<K>> {
    pub base: MapPairZoneAllocator<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>,
    pub _of: std::marker::PhantomData<(K, V, Compare)>,
}

#[cfg(feature = "v8")]
pub type ZoneMapSourceTextModuleDescriptorEntryAstRawString =
    ZoneMap<*const AstRawString, *const SourceTextModuleDescriptorEntry, less<*const AstRawString>>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Compare: Copy> ZoneMap<K, V, Compare> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapPairZoneAllocator::<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>::destroy(
            this as *mut MapPairZoneAllocator<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>,
        );
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        MapPairZoneAllocator::<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>::construct(
            this as *mut MapPairZoneAllocator<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>,
            rt::zeroed::<Compare>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer =
    ZoneMap<*const AstRawString, *const SourceTextModuleDescriptorEntry, AstRawStringComparer>;

#[cfg(feature = "v8")]
pub type ZoneMapAstRawString =
    ZoneMap<*const AstRawString, pair<*const AstRawString, ScannerLocation>, ImportAttributesKeyComparer>;

#[cfg(feature = "v8")]
pub type ZoneMapSourceTextModuleDescriptorEntryAstRawStringComparer_2 =
    ZoneMap<*const AstRawString, *mut SourceTextModuleDescriptorEntry, AstRawStringComparer>;

#[cfg(feature = "v8")]
pub type ZoneMapU32F64 = ZoneMap<f64, u32, less<f64>>;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapLess<K, V> {
    pub base: MapPairZoneAllocator<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>,
    pub _of: std::marker::PhantomData<(K, V)>,
}

#[cfg(feature = "v8")]
impl<V: Copy> ZoneMapLess<i32, V> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, V>, pair<i32, V>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, V>, pair<i32, V>>>>,
        >: rt::Destroy,
        unique_ptr_2<
            __tree_node_2<__value_type<i32, V>, pair<i32, V>>,
            __tree_tree_deleter<
                __value_type<i32, V>,
                __map_value_compare<i32, pair<i32, V>, less<i32>>,
                ZoneAllocator<pair<i32, V>>,
                ZoneAllocator<__tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
            >,
        >: rt::Destroy,
    {
        MapPairZoneAllocator::<i32, V, less<i32>, __tree_node_2<__value_type<i32, V>, pair<i32, V>>>::assign::<()>(
            this as *mut MapPairZoneAllocator<i32, V, less<i32>, __tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
            p1 as *const MapPairZoneAllocator<i32, V, less<i32>, __tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
        );
        this
    }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> ZoneMapLess<K, V> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>::destroy_2(
            this as *mut MapPairZoneAllocator<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>::construct(
            this as *mut MapPairZoneAllocator<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>,
            rt::zeroed::<less<K>>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneMapI32ZoneMapPtr = ZoneMap<i32, *mut ZoneMap<i32, *mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type ZoneMapNodePtrPersistentMapI32 = ZoneMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> ZoneMap<K, V, less<K>> {
    #[inline]
    pub unsafe fn assign<T: Copy>(this: *mut Self, p1: *const Self) -> *mut Self
    where
        TreeCopyAssignTreeClosure<
            __value_type<K, V>,
            __map_value_compare<K, pair<K, V>, less<K>>,
            ZoneAllocator<pair<K, V>>,
        >: Call_2<K, V, T>,
        __tree_2<
            __value_type<K, V>,
            __map_value_compare<K, pair<K, V>, less<K>>,
            ZoneAllocator<pair<K, V>>,
            ZoneAllocator<__tree_node<__value_type<K, V>, pair<K, V>>>,
        >: CopyConstructTree<__tree_node<__value_type<K, V>, pair<K, V>>, ()>,
    {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node<__value_type<K, V>, pair<K, V>>>::assign::<T>(
            this as *mut MapPairZoneAllocator<K, V, less<K>, __tree_node<__value_type<K, V>, pair<K, V>>>,
            p1 as *const MapPairZoneAllocator<K, V, less<K>, __tree_node<__value_type<K, V>, pair<K, V>>>,
        );
        this
    }
}

#[cfg(feature = "v8")]
pub type ZoneMapBranchCondition = ZoneMap<pair<*mut Node, usize>, BranchCondition, LessNode>;

#[cfg(feature = "v8")]
pub type ZoneMapNodeWithType = ZoneMap<pair<*mut Node, usize>, NodeWithType, LessNode>;

#[cfg(feature = "v8")]
pub type ZoneMapInstructionOperand =
    ZoneMap<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand, DelayedInsertionMapCompare>;

#[cfg(feature = "v8")]
pub type ZoneMapI32SlotKind = ZoneMap<TupleI32Void, i32, less<TupleI32Void>>;

#[cfg(feature = "v8")]
pub type ZoneMapInliningTree = ZoneMap<u32, Vector<*mut InliningTree>>;

#[cfg(feature = "v8")]
pub type ZoneMapNodePtrPersistentMapU32 = ZoneMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>;

#[cfg(feature = "v8")]
pub type ZoneMapTree = ZoneMap<ConstVector<u32>, *mut Tree, CharacterClassStringLess>;

#[cfg(feature = "v8")]
pub type ZoneMapU32Smi = ZoneMap<TaggedSmi, u32, less<TaggedSmi>>;

#[cfg(feature = "v8")]
pub type ZoneMapMigrateMovesDummy = ZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>>;

#[cfg(feature = "v8")]
pub type ZoneMapUsizeMoveKey = ZoneMap<MoveKey, usize, less<MoveKey>>;

#[cfg(feature = "v8")]
pub type ZoneMapNodePtrBasicBlock = ZoneMap<*mut BasicBlock, *mut Node, less<*mut BasicBlock>>;

#[cfg(feature = "v8")]
pub type ZoneMapUsePosition = ZoneMap<*mut InstructionOperand, *mut UsePosition, less<*mut InstructionOperand>>;

#[cfg(feature = "v8")]
pub type ZoneMapI32InstructionOperand = ZoneMap<InstructionOperand, i32, OperandAsKeyLess>;

#[cfg(feature = "v8")]
pub type ZoneMapAssessment = ZoneMap<InstructionOperand, *mut Assessment, OperandAsKeyLess>;

#[cfg(feature = "v8")]
pub type ZoneMapMapRefZoneVector = ZoneMap<MapRef, ZoneVector<MapRef>, less<MapRef>>;

#[cfg(feature = "v8")]
pub type ZoneMapMapRefZoneCompactSet = ZoneMap<*mut Node, ZoneCompactSet<MapRef>, less<*mut Node>>;

#[cfg(feature = "v8")]
impl<V: Copy> ZoneMap<*mut Node, V, less<*mut Node>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        __tree_2<
            __value_type<*mut Node, V>,
            __map_value_compare<*mut Node, pair<*mut Node, V>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, V>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>>,
        >: CopyConstructTree<__tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>, ()>,
    {
        MapPairZoneAllocator::<
            *mut Node,
            V,
            less<*mut Node>,
            __tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>,
        >::construct_copy(
            this as *mut MapPairZoneAllocator<
                *mut Node,
                V,
                less<*mut Node>,
                __tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>,
            >,
            p1 as *const MapPairZoneAllocator<
                *mut Node,
                V,
                less<*mut Node>,
                __tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneMapNodePtrZoneVector = ZoneMap<*mut Node, ZoneVector<*mut Node>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneMapFieldInfo = ZoneMap<*mut Node, CsaLoadEliminationFieldInfo, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneMapFieldInfo_2 = ZoneMap<*mut Node, LoadEliminationFieldInfo, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneMapNodePtrPersistentMapNodeFieldInfo =
    ZoneMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneMapFieldOrElementValue = ZoneMap<*mut Node, FieldOrElementValue, less<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneMapBlockAssessments = ZoneMap<RpoNumber, *mut BlockAssessments, less<RpoNumber>>;

#[cfg(feature = "v8")]
pub type ZoneMapDelayedAssessments = ZoneMap<RpoNumber, *mut DelayedAssessments, less<RpoNumber>>;

#[cfg(feature = "v8")]
pub type ZoneMapChooseOneOfTwoPredecessorStatesDummy =
    ZoneMap<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, less<*mut TopLevelLiveRange>>;

#[cfg(feature = "v8")]
pub type ZoneMapComputeStateFromManyPredecessorsVote =
    ZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>;

#[cfg(feature = "v8")]
pub type ZoneMapI32TopLevelLiveRange = ZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>>;

#[cfg(feature = "v8")]
pub type ZoneMapAllocatedOperand = ZoneMap<*mut TopLevelLiveRange, *mut AllocatedOperand, less<*mut TopLevelLiveRange>>;

#[cfg(feature = "v8")]
pub type ZoneMapNodePtrVariable = ZoneMap<Variable, *mut Node, less<Variable>>;

#[cfg(feature = "v8")]
pub type ZoneMapUsizeOpIndex = ZoneMap<OpIndex, usize, less<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneMapInlinedAllocation = ZoneMap<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>;

#[cfg(feature = "v8")]
pub type ZoneMapI32ZoneListPtr =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>>;

#[cfg(feature = "v8")]
pub type ZoneMapI32ZoneListPtr_2 =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>>;

#[cfg(feature = "v8")]
pub type ZoneMapI32ZoneListPtr_3 =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>>;

#[cfg(feature = "v8")]
pub type ZoneMapI32ZoneListPtr_4 =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>>;

#[cfg(feature = "v8")]
impl ConstructCopy<*mut ZoneMapLess<i32, i32>, 0, (), (), (), (), (), (), (), (), (), (), 0> for ZoneMapLess<i32, i32> {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ZoneMapLess::<i32, i32>::construct_move(this, p1) }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for ZoneMapLess<K, V> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ZoneMapLess::<K, V>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Compare: Copy> rt::Destroy for ZoneMap<K, V, Compare> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneMap<K, V, Compare>) { ZoneMap::<K, V, Compare>::destroy(this) }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Compare: Copy> Construct for ZoneMap<K, V, Compare> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { ZoneMap::<K, V, Compare>::construct(this, zone) }
}

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> Construct for ZoneMapLess<K, V> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { ZoneMapLess::<K, V>::construct(this, zone) }
}

/// A wrapper subclass for std::unordered_map to make it easy to construct one
/// that uses a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedMap<K, V, Hash, KeyEqual = equal_to<K>> {
    pub base: UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>,
    pub _of: std::marker::PhantomData<(K, V, Hash, KeyEqual)>,
}

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapIterationCount = ZoneUnorderedMap<*const Block, IterationCount, hash<*const Block>>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapPairZoneAllocator::<K, V, Hash, KeyEqual>::destroy(
            this as *mut UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>,
        );
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        UnorderedMapPairZoneAllocator::<K, V, Hash, KeyEqual>::destroy_2(
            this as *mut UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>,
        );
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        UnorderedMapPairZoneAllocator::<K, V, Hash, KeyEqual>::construct(
            this as *mut UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapLoopInfo = ZoneUnorderedMap<*const Block, LoopFinderLoopInfo, hash<*const Block>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapSimd128ReplaceLaneOp =
    ZoneUnorderedMap<*const LoadOp, *const Simd128ReplaceLaneOp, hash<*const LoadOp>, equal_to<*const LoadOp>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp = ZoneUnorderedMap<
    *const Simd128ReplaceLaneOp,
    OpIndex,
    hash<*const Simd128ReplaceLaneOp>,
    equal_to<*const Simd128ReplaceLaneOp>,
>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapBlock = ZoneUnorderedMap<
    *const maglev_basic_block::BasicBlock,
    *mut Block,
    hash<*const maglev_basic_block::BasicBlock>,
    equal_to<*const maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapOpIndexNodeBase =
    ZoneUnorderedMap<*const NodeBase, OpIndex, hash<*const NodeBase>, equal_to<*const NodeBase>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapOpIndexSnapshotTableKeyDoublyThreadedList =
    ZoneUnorderedMap<i32, DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex_2, OffsetListTraits>, hash<i32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapConstant = ZoneUnorderedMap<i32, Constant, hash<i32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapScheduleGraphNode = ZoneUnorderedMap<i32, *mut ScheduleGraphNode, hash<i32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapNodePtrI32 = ZoneUnorderedMap<i32, *mut Node, hash<i32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapValueNode = ZoneUnorderedMap<i32, SnapshotTableKey<*const ValueNode, NoKeyData>, hash<i32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapVariable = ZoneUnorderedMap<i32, SnapshotTableKeyVariableData, hash<i32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapNodePtrIsize = ZoneUnorderedMap<isize, *mut Node, hash<isize>, equal_to<isize>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapNodePtrI32Pair = ZoneUnorderedMap<pair<i32, i8>, *mut Node, HashI32I8, EqualToI32I8>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapNodePtrIsizePair = ZoneUnorderedMap<pair<isize, i8>, *mut Node, HashIsizeI8, EqualToIsize>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapNodePtrValueNode =
    ZoneUnorderedMap<tuple_2<*mut ValueNode, i32>, *mut maglev_ir::Node, HashValueNode>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapI32U32 = ZoneUnorderedMap<u32, i32, hash<u32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapFixedUInt16Array = ZoneUnorderedMap<u32, HandleByteArrayFixedUInt16Array, hash<u32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapCharacterRange = ZoneUnorderedMap<u32, *mut ZoneList<CharacterRange>, hash<u32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapVariableTrackerState = ZoneUnorderedMap<u32, VariableTrackerState, hash<u32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapVirtualObject = ZoneUnorderedMap<u32, *mut VirtualObject, hash<u32>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapModuleTypeIndex =
    ZoneUnorderedMap<Signature<ValueType>, ModuleTypeIndex, hash<Signature<ValueType>>, equal_to<Signature<ValueType>>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapProcessedFeedback =
    ZoneUnorderedMap<FeedbackSource, *const ProcessedFeedback, FeedbackSourceHash, FeedbackSourceEqual>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapCachedStateValues =
    ZoneUnorderedMap<FrameStateInput, *mut CachedStateValues, FrameStateInputHash, FrameStateInputEqual>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapBool = ZoneUnorderedMap<*mut Node, bool, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapI32Node = ZoneUnorderedMap<*mut Node, i32, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapNodePtrZoneVector =
    ZoneUnorderedMap<*mut Node, ZoneVector<*mut Node>, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapPropertyAccessInfo =
    ZoneUnorderedMap<PropertyAccessTarget, PropertyAccessInfo, PropertyAccessTargetHash, PropertyAccessTargetEqual>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapGapJumpRecordRecord =
    ZoneUnorderedMap<RpoNumber, ZoneVector<GapJumpRecordRecord>, RpoNumberHash, equal_to<RpoNumber>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapPackNodePtrZoneVector =
    ZoneUnorderedMap<OpIndex, ZoneVector<*mut PackNode>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapShufflePackNode =
    ZoneUnorderedMap<OpIndex, ZoneVector<*mut ShufflePackNode>, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapPackNodePtr = ZoneUnorderedMap<OpIndex, *mut PackNode, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapBaseData = ZoneUnorderedMap<OpIndex, BaseData, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapValueType = ZoneUnorderedMap<OpIndex, ValueType, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapOpIndexSnapshotTableKey = ZoneUnorderedMap<
    WasmMemoryAddress,
    SnapshotTableKeyKeyDataOpIndex_2,
    hash<WasmMemoryAddress>,
    equal_to<WasmMemoryAddress>,
>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedMapInlinedAllocation = ZoneUnorderedMap<
    *mut InlinedAllocation,
    *mut ZoneUnorderedSetInlinedAllocation,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
>;

/// A wrapper subclass for std::unordered_set to make it easy to construct one
/// that uses a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedSet<K, Hash, KeyEqual> {
    pub base: unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>,
    pub _of: std::marker::PhantomData<(K, Hash, KeyEqual)>,
}

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetCompilationDependencyHash =
    ZoneUnorderedSet<*const CompilationDependency, CompilationDependencyHash, CompilationDependencyEqual>;

#[cfg(feature = "v8")]
impl<K: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedSet<K, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unordered_set::<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>::destroy(
            this as *mut unordered_set<
                K,
                Hash,
                KeyEqual,
                ZoneAllocator<K>,
                HashTableZoneAllocator<K, Hash, KeyEqual, K>,
            >,
        );
    }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, bucket_count: usize) {
        unordered_set::<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>::construct_with_n_hf(this as *mut unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>, bucket_count, &rt::zeroed::<Hash>(), &rt::zeroed::<KeyEqual>(), &ZoneAllocator::<K>::new(zone));
    }
}

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetOperation =
    ZoneUnorderedSet<*const Operation, hash<*const Operation>, equal_to<*const Operation>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetHandleHash = ZoneUnorderedSet<Handle<String>, HandleHash<String>, HandleEqualTo<String>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetModuleHash =
    ZoneUnorderedSet<Tagged<SourceTextModule>, ModuleHash, equal_to<Tagged<SourceTextModule>>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetNode = ZoneUnorderedSet<*mut Node, hash<*mut Node>, equal_to<*mut Node>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetNodeHashCode = ZoneUnorderedSet<*mut Node, NodeHashCode, NodeEquals>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetOpIndex = ZoneUnorderedSet<OpIndex, hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneUnorderedSetInlinedAllocation =
    ZoneUnorderedSet<*mut InlinedAllocation, hash<*mut InlinedAllocation>, equal_to<*mut InlinedAllocation>>;

#[cfg(feature = "v8")]
impl<K: Copy, Hash: Copy> rt::Destroy for ZoneUnorderedSet<K, Hash, equal_to<K>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedSet<K, Hash, equal_to<K>>) {
        ZoneUnorderedSet::<K, Hash, equal_to<K>>::destroy(this)
    }
}

/// A wrapper subclass for base::SmallVector to make it easy to construct one
/// that uses a zone allocator.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallZoneVector<T, const SIZE: usize> {
    pub base: SmallVectorZoneAllocator<T, SIZE>,
}

#[cfg(feature = "v8")]
pub type SmallZoneVectorValueNodePtrPair = SmallZoneVector<pair<*mut ValueNode, Field>, 8>;

#[cfg(feature = "v8")]
pub type SmallZoneVectorValueNodePtrTuple = SmallZoneVector<tuple_2<*mut ValueNode, i32>, 8>;

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize> SmallZoneVector<T, SIZE> {
    #[inline]
    pub unsafe fn construct_move<const N: usize>(this: *mut Self, p1: *mut Self)
    where
        SmallVectorZoneAllocator<T, SIZE>: AssignMove_2,
    {
        SmallVectorZoneAllocator::<T, SIZE>::construct_move::<N>(
            this as *mut SmallVectorZoneAllocator<T, SIZE>,
            p1 as *mut SmallVectorZoneAllocator<T, SIZE>,
        );
    }

    /// Constructs an empty small vector.
    #[inline]
    pub unsafe fn construct<const N: usize>(this: *mut Self, zone: *mut Zone) {
        SmallVectorZoneAllocator::<T, SIZE>::construct::<N>(
            this as *mut SmallVectorZoneAllocator<T, SIZE>,
            ZoneAllocator::<T>::new(zone),
        );
    }

    #[inline]
    pub unsafe fn construct_with_size<const N: usize>(this: *mut Self, size: usize, zone: *mut Zone)
    where
        SmallVectorZoneAllocator<T, SIZE>: Resize_2,
    {
        SmallVectorZoneAllocator::<T, SIZE>::construct_with_size::<N>(
            this as *mut SmallVectorZoneAllocator<T, SIZE>,
            size,
            ZoneAllocator::<T>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize, const N: usize> ConstructCopy<*mut Zone, N, (), (), (), (), (), (), (), (), (), (), 0>
    for SmallZoneVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, zone: *mut Zone) {
        SmallZoneVector::<T, SIZE>::construct::<N>(this, zone)
    }
}

/// Used by SmallZoneMap below. Essentially a closure around placement-new of
/// the "full" fallback ZoneMap. Called once SmallMap grows beyond ARRAY_SIZE.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapInit<ZoneMap> {
    pub zone: *mut Zone,
    pub _of: std::marker::PhantomData<ZoneMap>,
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> ZoneMapInit<ZoneMap<T, U, V>> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call(self, map: *mut ZoneMap<T, U, V>) { ZoneMap::<T, U, V>::construct(map, self.zone); }
}

/// A wrapper subclass for base::SmallMap to make it easy to construct one that
/// uses a zone-allocated std::map as the fallback once the SmallMap outgrows
/// its inline storage.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallZoneMap<
    K,
    V,
    Compare = less<K>,
    T = SmallMap<ZoneMap<K, V, Compare>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, Compare>>, K, V>,
> {
    pub base: T,
    pub _of: std::marker::PhantomData<(K, V, Compare)>,
}

#[cfg(feature = "v8")]
pub type SmallZoneMapMigrateMovesDummy =
    SmallZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>, SmallMapMigrateMovesDummy>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Compare: Copy, T: Copy> SmallZoneMap<K, V, Compare, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: small_map::Destroy,
    {
        <T as small_map::Destroy>::destroy(this as *mut T);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone)
    where
        T: small_map::Construct<K, V, Compare>,
    {
        <T as small_map::Construct<K, V, Compare>>::construct(
            this as *mut T,
            ZoneMapInit::<ZoneMap<K, V, Compare>>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
pub type SmallZoneMapChooseOneOfTwoPredecessorStatesDummy = SmallZoneMap<
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
    less<*mut TopLevelLiveRange>,
    SmallMapChooseOneOfTwoPredecessorStatesDummy,
>;

#[cfg(feature = "v8")]
pub type SmallZoneMapComputeStateFromManyPredecessorsVote =
    SmallZoneMap<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>;

#[cfg(feature = "v8")]
pub type SmallZoneMapI32 =
    SmallZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>, SmallMapI32TopLevelLiveRange>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Compare: Copy, T: Copy> rt::Destroy for SmallZoneMap<K, V, Compare, T>
where
    T: small_map::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap<K, V, Compare, T>) { SmallZoneMap::<K, V, Compare, T>::destroy(this) }
}

/// A wrapper subclass for absl::flat_hash_map to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAbslFlatHashMap<K, V, Hash, KeyEqual> {
    pub base: flat_hash_map<
        K,
        V,
        Hash,
        KeyEqual,
        ZoneAllocator<pair<K, V>>,
        raw_hash_map<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
    >,
    pub _of: std::marker::PhantomData<(K, V, Hash, KeyEqual)>,
}

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapI32 =
    ZoneAbslFlatHashMap<*const AstRawString, i32, HashEqHash<*const AstRawString>, HashEqEq<*const AstRawString>>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneAbslFlatHashMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>: P,
    {
        flat_hash_map::<
            K,
            V,
            Hash,
            KeyEqual,
            ZoneAllocator<pair<K, V>>,
            raw_hash_map<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
        >::destroy::<0>(
            this as *mut flat_hash_map<
                K,
                V,
                Hash,
                KeyEqual,
                ZoneAllocator<pair<K, V>>,
                raw_hash_map<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
            >,
        );
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, bucket_count: usize)
    where
        FlatHashMapPolicy<K, V>: Value_2<Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
    {
        flat_hash_map::<
            K,
            V,
            Hash,
            KeyEqual,
            ZoneAllocator<pair<K, V>>,
            raw_hash_map<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
        >::construct::<false>(
            this as *mut flat_hash_map<
                K,
                V,
                Hash,
                KeyEqual,
                ZoneAllocator<pair<K, V>>,
                raw_hash_map<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
            >,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapSourcePosition = ZoneAbslFlatHashMap<
    *const Instruction,
    SourcePosition,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapAllocateOp = ZoneAbslFlatHashMap<
    *const AllocateOp,
    *const AllocateOp,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapU32AllocateOp =
    ZoneAbslFlatHashMap<*const AllocateOp, u32, HashEqHash<*const AllocateOp>, HashEqEq<*const AllocateOp>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBasicBlockBasicBlock = ZoneAbslFlatHashMap<
    *const maglev_basic_block::BasicBlock,
    *const maglev_basic_block::BasicBlock,
    HashEqHash<*const maglev_basic_block::BasicBlock>,
    HashEqEq<*const maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapOpIndexSnapshotTableKeyDoublyThreadedList = ZoneAbslFlatHashMap<
    i32,
    DoublyThreadedList<SnapshotTableKeyKeyDataOpIndex, late_load_elimination_reducer::OffsetListTraits>,
    Hash<i32>,
    equal_to<i32>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapStoreObservability =
    ZoneAbslFlatHashMap<pair<OpIndex, i32>, SnapshotTableKeyMaybeRedundantStoresKeyData, HashOpIndex, EqualToOpIndex>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapU32U32 = ZoneAbslFlatHashMap<u32, u32, Hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> ZoneAbslFlatHashMap<K, V, Hash<K>, equal_to<K>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: P,
    {
        flat_hash_map::<
            K,
            V,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<pair<K, V>>,
            raw_hash_map<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
        >::destroy_4(
            this as *mut flat_hash_map<
                K,
                V,
                Hash<K>,
                equal_to<K>,
                ZoneAllocator<pair<K, V>>,
                raw_hash_map<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, zone: *mut Zone, bucket_count: usize)
    where
        FlatHashMapPolicy<K, V>: Value_2<Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
    {
        flat_hash_map::<
            K,
            V,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<pair<K, V>>,
            raw_hash_map<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
        >::construct::<true>(
            this as *mut flat_hash_map<
                K,
                V,
                Hash<K>,
                equal_to<K>,
                ZoneAllocator<pair<K, V>>,
                raw_hash_map<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
            >,
            bucket_count,
            rt::zeroed::<Hash<K>>(),
            rt::zeroed::<equal_to<K>>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBlockPhis =
    ZoneAbslFlatHashMap<*mut Block, BlockPhis, HashEqHash<*mut Block>, HashEqEq<*mut Block>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapVariable = ZoneAbslFlatHashMap<
    BlockIndex,
    optional_2<ZoneVectorVariable, OptionalMoveBaseVariablePairZoneVector>,
    Hash<BlockIndex>,
    equal_to<BlockIndex>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapOpIndexSnapshotTableKey =
    ZoneAbslFlatHashMap<MemoryAddress, SnapshotTableKeyKeyDataOpIndex, Hash<MemoryAddress>, equal_to<MemoryAddress>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapOpIndexZoneVector =
    ZoneAbslFlatHashMap<OpIndex, ZoneVector<OpIndex>, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBaseData =
    ZoneAbslFlatHashMap<OpIndex, late_load_elimination_reducer::BaseData, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBlockIndex = ZoneAbslFlatHashMap<OpIndex, BlockIndex, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBool =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<bool, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapMapMaskAndOr =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapValueType =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<ValueType, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator =
    ZoneAbslFlatHashMap<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator, Hash<OpIndex>, equal_to<OpIndex>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapElidedStringPart =
    ZoneAbslFlatHashMap<V<String>, pair<ElidedStringPart, ElidedStringPart>, Hash<V<String>>, equal_to<V<String>>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapPhiPtrPairZoneVectorPtr = ZoneAbslFlatHashMap<
    *mut maglev_basic_block::BasicBlock,
    *mut ZoneVectorPhi,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapMaybeSnapshot = ZoneAbslFlatHashMap<
    *mut maglev_basic_block::BasicBlock,
    MaybeSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBasicBlockBasicBlock_2 = ZoneAbslFlatHashMap<
    *mut maglev_basic_block::BasicBlock,
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapRegister =
    ZoneAbslFlatHashMap<*mut DeoptFrame, pair<Register, i32>, HashEqHash<*mut DeoptFrame>, HashEqEq<*mut DeoptFrame>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBasicBlockInlinedAllocation = ZoneAbslFlatHashMap<
    *mut InlinedAllocation,
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapCandidateStatus = ZoneAbslFlatHashMap<
    *mut InlinedAllocation,
    CandidateStatus,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapValueNodePtrLoadTaggedField = ZoneAbslFlatHashMap<
    *mut LoadTaggedField,
    *mut ValueNode,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapSnapshotTableSnapshot = ZoneAbslFlatHashMap<
    *mut NodeBase,
    SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapKey =
    ZoneAbslFlatHashMap<ObjectField, SnapshotTableKeyObjectField, Hash<ObjectField>, equal_to<ObjectField>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapValueNodePtrSnapshotTableKey = ZoneAbslFlatHashMap<
    *mut Phi,
    SnapshotTableKey<*mut ValueNode, NoKeyData>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapPhiPtr = ZoneAbslFlatHashMap<*mut Phi, *mut Phi, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapIsize =
    ZoneAbslFlatHashMap<*mut ValueNode, isize, HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapBasicBlockValueNode = ZoneAbslFlatHashMap<
    *mut ValueNode,
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashMapValueNodePtrValueNode =
    ZoneAbslFlatHashMap<*mut ValueNode, *mut ValueNode, HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>>;

#[cfg(feature = "v8")]
impl<K: Copy, V: Copy> rt::Destroy for ZoneAbslFlatHashMap<K, V, HashEqHash<K>, HashEqEq<K>>
where
    RawHashSetZoneAllocator<FlatHashMapPolicy<K, V>, HashEqHash<K>, HashEqEq<K>, ZoneAllocator<pair<K, V>>>: P,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashMap<K, V, HashEqHash<K>, HashEqEq<K>>) {
        ZoneAbslFlatHashMap::<K, V, HashEqHash<K>, HashEqEq<K>>::destroy(this)
    }
}

/// A wrapper subclass for absl::flat_hash_set to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAbslFlatHashSet<K, Hash, KeyEqual> {
    pub base: flat_hash_set<
        K,
        Hash,
        KeyEqual,
        ZoneAllocator<K>,
        RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
    >,
    pub _of: std::marker::PhantomData<(K, Hash, KeyEqual)>,
}

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashSetU32 = ZoneAbslFlatHashSet<u32, Hash<u32>, equal_to<u32>>;

#[cfg(feature = "v8")]
impl<K: Copy> ZoneAbslFlatHashSet<K, Hash<K>, equal_to<K>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Hash<K>, equal_to<K>, ZoneAllocator<K>>: P,
    {
        flat_hash_set::<
            K,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<K>,
            RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Hash<K>, equal_to<K>, ZoneAllocator<K>>,
        >::destroy_5(
            this as *mut flat_hash_set<
                K,
                Hash<K>,
                equal_to<K>,
                ZoneAllocator<K>,
                RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Hash<K>, equal_to<K>, ZoneAllocator<K>>,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashSetNone = ZoneAbslFlatHashSet<V<None_>, Hash<V<None_>>, equal_to<V<None_>>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashSetBasicBlock = ZoneAbslFlatHashSet<
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

#[cfg(feature = "v8")]
impl<T: Copy> ZoneAbslFlatHashSet<*mut T, HashEqHash<*mut T>, HashEqEq<*mut T>> {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: flat_hash_set::<
                *mut T,
                HashEqHash<*mut T>,
                HashEqEq<*mut T>,
                ZoneAllocator<*mut T>,
                RawHashSetZoneAllocator<
                    FlatHashSetPolicy<*mut T>,
                    HashEqHash<*mut T>,
                    HashEqEq<*mut T>,
                    ZoneAllocator<*mut T>,
                >,
            >::new_move::<false, *mut T, (), (), false>(
                p1 as *mut flat_hash_set<
                    *mut T,
                    HashEqHash<*mut T>,
                    HashEqEq<*mut T>,
                    ZoneAllocator<*mut T>,
                    RawHashSetZoneAllocator<
                        FlatHashSetPolicy<*mut T>,
                        HashEqHash<*mut T>,
                        HashEqEq<*mut T>,
                        ZoneAllocator<*mut T>,
                    >,
                >,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        RawHashSetZoneAllocator<FlatHashSetPolicy<*mut T>, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<*mut T>>:
            P,
    {
        flat_hash_set::<
            *mut T,
            HashEqHash<*mut T>,
            HashEqEq<*mut T>,
            ZoneAllocator<*mut T>,
            RawHashSetZoneAllocator<
                FlatHashSetPolicy<*mut T>,
                HashEqHash<*mut T>,
                HashEqEq<*mut T>,
                ZoneAllocator<*mut T>,
            >,
        >::destroy_4::<0>(
            this as *mut flat_hash_set<
                *mut T,
                HashEqHash<*mut T>,
                HashEqEq<*mut T>,
                ZoneAllocator<*mut T>,
                RawHashSetZoneAllocator<
                    FlatHashSetPolicy<*mut T>,
                    HashEqHash<*mut T>,
                    HashEqEq<*mut T>,
                    ZoneAllocator<*mut T>,
                >,
            >,
        );
    }
}

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashSetDeoptFrame =
    ZoneAbslFlatHashSet<*mut DeoptFrame, HashEqHash<*mut DeoptFrame>, HashEqEq<*mut DeoptFrame>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashSetPhi = ZoneAbslFlatHashSet<*mut Phi, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>>;

#[cfg(feature = "v8")]
pub type ZoneAbslFlatHashSetValueNode =
    ZoneAbslFlatHashSet<*mut ValueNode, HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>>;

#[cfg(feature = "v8")]
impl<K: Copy, Hash: Copy, KeyEqual: Copy> ZoneAbslFlatHashSet<K, Hash, KeyEqual> {
    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, bucket_count: usize)
    where
        FlatHashSetPolicy<K>: Value_2<Hash, KeyEqual, ZoneAllocator<K>>,
    {
        flat_hash_set::<
            K,
            Hash,
            KeyEqual,
            ZoneAllocator<K>,
            RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
        >::construct(
            this as *mut flat_hash_set<
                K,
                Hash,
                KeyEqual,
                ZoneAllocator<K>,
                RawHashSetZoneAllocator<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
            >,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<K>::new(zone),
        );
    }
}

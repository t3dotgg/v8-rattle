// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-allocator.h

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::lib::hash_table::__hash_node;
use crate::lib::tree::__tree_node;
use crate::lib::tuple::{TupleI32Void, tuple_2};
use crate::lib::utility::{
    PairAstRawStringPtr, PairCapturePtrConst, PairFunctionSigSignatureConst, PairI32ConstI32ZoneMapPtr,
    PairI32ConstNode, PairI32ConstOpIndex_2, PairI32ConstValueNode, PairI32PairConstNode,
    PairInlinedAllocationPtrConst, PairIsizePairConstNode, PairMapRefConst, PairModuleHandleConst, PairNodePtr,
    PairNodePtrConst, PairNodePtrFieldInfo, PairNodePtrFieldOrElementValue, PairNodePtrPairConstBranchCondition,
    PairNodePtrPairConstNodeWithType, PairOpIndexConstPackNode, PairOpIndexConstShufflePackNode,
    PairParallelMovePtrPairConst, PairRpoNumberConst, PairStringHandleConst, PairU32ConstCharacterRange,
    PairU32ConstInliningTree, PairU32ConstNode, PairU32VectorConst, PairValueNodePtrTupleConst, pair,
};
use crate::opaque::{
    HashValueTypeCharacterRange, HashValueTypeGapJumpRecordRecord, HashValueTypeModuleTypeIndex,
    HashValueTypeNodePtrI32, HashValueTypeNodePtrIsize, HashValueTypeNodePtrValueNode, HashValueTypeNodePtrZoneVector,
    HashValueTypeObjectString, HashValueTypeOpIndex, HashValueTypePackNode, HashValueTypeShufflePackNode,
    HashValueTypeUnorderedStringSet, HashValueTypeValueNode, ValueTypeAstRawString, ValueTypeBranchCondition,
    ValueTypeI32ZoneListPtr, ValueTypeI32ZoneMapPtr, ValueTypeInlinedAllocation, ValueTypeInliningTree,
    ValueTypeInstructionOperand, ValueTypeMapRefZoneCompactSet, ValueTypeMapRefZoneVector,
    ValueTypeNodePtrPersistentMapI32, ValueTypeNodePtrPersistentMapNodeFieldInfo,
    ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, ValueTypeNodePtrPersistentMapU32, ValueTypeNodePtrZoneVector,
    ValueTypeNodeWithType, ValueTypeTree,
};
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstModuleRequest, SourceTextModuleDescriptorEntry};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::code_memory_access;
use crate::src::common::code_memory_access::{Allocate, Deallocate};
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction::{AllocatedOperand, Constant, Instruction, InstructionOperand, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector::{CachedStateValues, FrameStateInput};
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote, LiveRange, PhiMapValue,
    TopLevelLiveRange, UsePosition,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, DelayedAssessments, PendingAssessment,
};
use crate::src::compiler::bytecode_graph_builder::BytecodeGraphBuilderEnvironment;
use crate::src::compiler::code_assembler::CodeAssemblerVariableImpl;
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::{Variable, VariableTrackerState, VirtualObject};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristicCandidate;
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseData, KeyData, MemoryAddress};
use crate::src::compiler::turboshaft::loop_finder::LoopFinderLoopInfo;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::IterationCount;
use crate::src::compiler::turboshaft::operations::{AllocateOp, LoadOp, Operation, Simd128ReplaceLaneOp, VariableData};
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableKeyKeyDataOpIndex, SnapshotTableKeyKeyDataOpIndex_2, SnapshotTableKeyObjectField,
    SnapshotTableKeyVariableData, SnapshotTableSnapshotData,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducerDeduplicator;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::handles::handles::HandleByteArrayFixedUInt16Array;
use crate::src::maglev::maglev_basic_block;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph_builder::OsrScopeState;
use crate::src::maglev::maglev_ir::{
    Field, Float64Constant, HeapConstant, HoleyFloat64Constant, InlinedAllocation, Int32Constant, IntPtrConstant,
    LoadTaggedField, NodeBase, Phi, PropertyKey, RootConstant, SmiConstant, TaggedIndexConstant, TrustedConstant,
    Uint32Constant, ValueNode,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::roots::roots::RootIndex;
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneUnorderedSetInlinedAllocation, ZoneVectorPhi};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator<T> {
    pub zone: *mut Zone,
    pub _of: std::marker::PhantomData<T>,
}

pub type ZoneAllocatorCompilationDependency =
    ZoneAllocator<__hash_node<*const CompilationDependency, *const CompilationDependency>>;

pub type ZoneAllocatorOperation = ZoneAllocator<__hash_node<*const Operation, *const Operation>>;

pub type ZoneAllocatorI32HashValueTypeHashNodeOpIndex =
    ZoneAllocator<__hash_node<HashValueTypeOpIndex, PairI32ConstOpIndex_2>>;

pub type ZoneAllocatorI32HashValueTypeHashNodeValueNode =
    ZoneAllocator<__hash_node<HashValueTypeValueNode, PairI32ConstValueNode>>;

pub type ZoneAllocatorI32PairHashValueTypeHashNode =
    ZoneAllocator<__hash_node<HashValueTypeNodePtrI32, PairI32PairConstNode>>;

pub type ZoneAllocatorIsizePairHashValueTypeHashNode =
    ZoneAllocator<__hash_node<HashValueTypeNodePtrIsize, PairIsizePairConstNode>>;

pub type ZoneAllocatorValueNodePtrTupleHashValueTypeHashNode =
    ZoneAllocator<__hash_node<HashValueTypeNodePtrValueNode, PairValueNodePtrTupleConst>>;

pub type ZoneAllocatorU32HashValueTypeHashNode =
    ZoneAllocator<__hash_node<HashValueTypeCharacterRange, PairU32ConstCharacterRange>>;

pub type ZoneAllocatorModule = ZoneAllocator<__hash_node<HashValueTypeUnorderedStringSet, PairModuleHandleConst>>;

pub type ZoneAllocatorString = ZoneAllocator<__hash_node<HashValueTypeObjectString, PairStringHandleConst>>;

pub type ZoneAllocatorFunctionSig =
    ZoneAllocator<__hash_node<HashValueTypeModuleTypeIndex, PairFunctionSigSignatureConst>>;

pub type ZoneAllocatorNodePtrHashValueTypeHashNode =
    ZoneAllocator<__hash_node<HashValueTypeNodePtrZoneVector, PairNodePtrConst>>;

pub type ZoneAllocatorRpoNumberHashValueTypeHashNode =
    ZoneAllocator<__hash_node<HashValueTypeGapJumpRecordRecord, PairRpoNumberConst>>;

pub type ZoneAllocatorOpIndexHashValueTypeHashNodePackNode =
    ZoneAllocator<__hash_node<HashValueTypePackNode, PairOpIndexConstPackNode>>;

pub type ZoneAllocatorOpIndexHashValueTypeHashNodeShufflePackNode =
    ZoneAllocator<__hash_node<HashValueTypeShufflePackNode, PairOpIndexConstShufflePackNode>>;

pub type ZoneAllocatorNodePtrHashNode = ZoneAllocator<__hash_node<*mut Node, *mut Node>>;

pub type ZoneAllocatorOpIndexHashNode = ZoneAllocator<__hash_node<OpIndex, OpIndex>>;

pub type ZoneAllocatorInlinedAllocationPtrHashNode =
    ZoneAllocator<__hash_node<*mut InlinedAllocation, *mut InlinedAllocation>>;

pub type ZoneAllocatorAstModuleRequest = ZoneAllocator<__tree_node<*const AstModuleRequest, *const AstModuleRequest>>;

pub type ZoneAllocatorBlockPtrTreeNode = ZoneAllocator<__tree_node<*const Block, *const Block>>;

pub type ZoneAllocatorAstRawStringPtrValueTypeTreeNode =
    ZoneAllocator<__tree_node<ValueTypeAstRawString, PairAstRawStringPtr>>;

pub type ZoneAllocatorI32ValueTypeTreeNodeI32 =
    ZoneAllocator<__tree_node<ValueTypeI32ZoneMapPtr, PairI32ConstI32ZoneMapPtr>>;

pub type ZoneAllocatorI32ValueTypeTreeNodeNode =
    ZoneAllocator<__tree_node<ValueTypeNodePtrPersistentMapI32, PairI32ConstNode>>;

pub type ZoneAllocatorNodePtrPairValueTypeTreeNodeBranchCondition =
    ZoneAllocator<__tree_node<ValueTypeBranchCondition, PairNodePtrPairConstBranchCondition>>;

pub type ZoneAllocatorNodePtrPairValueTypeTreeNodeNodeWithType =
    ZoneAllocator<__tree_node<ValueTypeNodeWithType, PairNodePtrPairConstNodeWithType>>;

pub type ZoneAllocatorParallelMove =
    ZoneAllocator<__tree_node<ValueTypeInstructionOperand, PairParallelMovePtrPairConst>>;

pub type ZoneAllocatorU32ValueTypeTreeNodeInliningTree =
    ZoneAllocator<__tree_node<ValueTypeInliningTree, PairU32ConstInliningTree>>;

pub type ZoneAllocatorU32ValueTypeTreeNodeNode =
    ZoneAllocator<__tree_node<ValueTypeNodePtrPersistentMapU32, PairU32ConstNode>>;

pub type ZoneAllocatorU32VectorValueTypeTreeNode = ZoneAllocator<__tree_node<ValueTypeTree, PairU32VectorConst>>;

pub type ZoneAllocatorMapRef = ZoneAllocator<__tree_node<ValueTypeMapRefZoneVector, PairMapRefConst>>;

pub type ZoneAllocatorNodePtrValueTypeTreeNodeMapRef =
    ZoneAllocator<__tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>>;

pub type ZoneAllocatorNodePtrValueTypeTreeNodeNodePtrZoneVector =
    ZoneAllocator<__tree_node<ValueTypeNodePtrZoneVector, PairNodePtrConst>>;

pub type ZoneAllocatorNodePtrValueTypeTreeNodeNodePtrPersistentMapFieldInfo =
    ZoneAllocator<__tree_node<ValueTypeNodePtrPersistentMapNodeFieldInfo, PairNodePtrFieldInfo>>;

pub type ZoneAllocatorNodePtrValueTypeTreeNodeNodePtrPersistentMapFieldOrElementValue =
    ZoneAllocator<__tree_node<ValueTypeNodePtrPersistentMapNodeFieldOrElementValue, PairNodePtrFieldOrElementValue>>;

pub type ZoneAllocatorInlinedAllocationPtrValueTypeTreeNode =
    ZoneAllocator<__tree_node<ValueTypeInlinedAllocation, PairInlinedAllocationPtrConst>>;

pub type ZoneAllocatorCapture = ZoneAllocator<__tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst>>;

pub type ZoneAllocatorCodeAssemblerVariableImpl =
    ZoneAllocator<__tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>>;

pub type ZoneAllocatorInstructionOperandTreeNode = ZoneAllocator<__tree_node<InstructionOperand, InstructionOperand>>;

pub type ZoneAllocatorJSInliningHeuristicCandidate =
    ZoneAllocator<__tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>>;

pub type ZoneAllocatorLiveRange = ZoneAllocator<__tree_node<*mut LiveRange, *mut LiveRange>>;

pub type ZoneAllocatorNodePtrTreeNode = ZoneAllocator<__tree_node<*mut Node, *mut Node>>;

pub type ZoneAllocatorInlinedAllocationPtrTreeNode =
    ZoneAllocator<__tree_node<*mut InlinedAllocation, *mut InlinedAllocation>>;

pub type ZoneAllocatorPropertyKey = ZoneAllocator<__tree_node<PropertyKey, PropertyKey>>;

pub type ZoneAllocatorValueNodePtrTreeNode = ZoneAllocator<__tree_node<*mut ValueNode, *mut ValueNode>>;

pub type ZoneAllocatorF64 = ZoneAllocator<pair<f64, u32>>;

pub type ZoneAllocatorI32PairOsrScopeState = ZoneAllocator<pair<i32, OsrScopeState>>;

pub type ZoneAllocatorI32PairI32 = ZoneAllocator<pair<i32, i32>>;

pub type ZoneAllocatorI32PairU32 = ZoneAllocator<pair<i32, u32>>;

pub type ZoneAllocatorI32PairBasicBlock = ZoneAllocator<pair<i32, *mut BasicBlock>>;

pub type ZoneAllocatorI32PairBytecodeGraphBuilderEnvironment =
    ZoneAllocator<pair<i32, *mut BytecodeGraphBuilderEnvironment>>;

pub type ZoneAllocatorI32PairConstant = ZoneAllocator<pair<i32, Constant>>;

pub type ZoneAllocatorI32PairInductionVariable = ZoneAllocator<pair<i32, *mut InductionVariable>>;

pub type ZoneAllocatorI32PairScheduleGraphNode = ZoneAllocator<pair<i32, *mut ScheduleGraphNode>>;

pub type ZoneAllocatorI32PairNode = ZoneAllocator<pair<i32, *mut Node>>;

pub type ZoneAllocatorI32PairPhiMapValue = ZoneAllocator<pair<i32, *mut PhiMapValue>>;

pub type ZoneAllocatorI32PairVariable = ZoneAllocator<pair<i32, SnapshotTableKeyVariableData>>;

pub type ZoneAllocatorI32PairContextScopeInfo = ZoneAllocator<pair<i32, ContextScopeInfo>>;

pub type ZoneAllocatorI32PairInt32Constant = ZoneAllocator<pair<i32, *mut Int32Constant>>;

pub type ZoneAllocatorI32PairSmiConstant = ZoneAllocator<pair<i32, *mut SmiConstant>>;

pub type ZoneAllocatorI32PairTaggedIndexConstant = ZoneAllocator<pair<i32, *mut TaggedIndexConstant>>;

pub type ZoneAllocatorIsizePairNode = ZoneAllocator<pair<isize, *mut Node>>;

pub type ZoneAllocatorIsizePairIntPtrConstant = ZoneAllocator<pair<isize, *mut IntPtrConstant>>;

pub type ZoneAllocatorSlotKind = ZoneAllocator<pair<TupleI32Void, i32>>;

pub type ZoneAllocatorU32PairBool = ZoneAllocator<pair<u32, bool>>;

pub type ZoneAllocatorU32PairI32 = ZoneAllocator<pair<u32, i32>>;

pub type ZoneAllocatorU32PairU32 = ZoneAllocator<pair<u32, u32>>;

pub type ZoneAllocatorU32PairFixedUInt16Array = ZoneAllocator<pair<u32, HandleByteArrayFixedUInt16Array>>;

pub type ZoneAllocatorU32PairNodeObservation = ZoneAllocator<pair<u32, *mut NodeObservation>>;

pub type ZoneAllocatorU32PairVariableTrackerState = ZoneAllocator<pair<u32, VariableTrackerState>>;

pub type ZoneAllocatorU32PairVirtualObject = ZoneAllocator<pair<u32, *mut VirtualObject>>;

pub type ZoneAllocatorU32PairUint32Constant = ZoneAllocator<pair<u32, *mut Uint32Constant>>;

pub type ZoneAllocatorU32PairMovableLabel = ZoneAllocator<pair<u32, MovableLabel>>;

pub type ZoneAllocatorUsizeFloat64Constant = ZoneAllocator<pair<usize, *mut Float64Constant>>;

pub type ZoneAllocatorUsizeHeapConstant = ZoneAllocator<pair<usize, *mut HeapConstant>>;

pub type ZoneAllocatorUsizeHoleyFloat64Constant = ZoneAllocator<pair<usize, *mut HoleyFloat64Constant>>;

pub type ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry =
    ZoneAllocator<pair<*const AstRawString, *const SourceTextModuleDescriptorEntry>>;

pub type ZoneAllocatorAstRawStringPtrPairI32 = ZoneAllocator<pair<*const AstRawString, i32>>;

pub type ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2 =
    ZoneAllocator<pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>>;

pub type ZoneAllocatorRootIndex = ZoneAllocator<pair<RootIndex, *mut RootConstant>>;

pub type ZoneAllocatorSmi = ZoneAllocator<pair<TaggedSmi, u32>>;

pub type ZoneAllocatorMoveKeyMigrateMovesDummy = ZoneAllocator<pair<MoveKey, MigrateMovesDummy>>;

pub type ZoneAllocatorMoveKeyUsize = ZoneAllocator<pair<MoveKey, usize>>;

pub type ZoneAllocatorFeedbackSource = ZoneAllocator<pair<FeedbackSource, *const ProcessedFeedback>>;

pub type ZoneAllocatorHeapObjectRefHeapConstant = ZoneAllocator<pair<HeapObjectRef, *mut HeapConstant>>;

pub type ZoneAllocatorHeapObjectRefTrustedConstant = ZoneAllocator<pair<HeapObjectRef, *mut TrustedConstant>>;

pub type ZoneAllocatorInstruction = ZoneAllocator<pair<*const Instruction, SourcePosition>>;

pub type ZoneAllocatorInstructionOperandPairI32 = ZoneAllocator<pair<InstructionOperand, i32>>;

pub type ZoneAllocatorInstructionOperandPairAssessment = ZoneAllocator<pair<InstructionOperand, *mut Assessment>>;

pub type ZoneAllocatorFrameStateInput = ZoneAllocator<pair<FrameStateInput, *mut CachedStateValues>>;

pub type ZoneAllocatorPendingAssessmentPtrPairPtr = ZoneAllocator<*mut pair<*const PendingAssessment, i32>>;

pub type ZoneAllocatorPendingAssessmentPtrPair = ZoneAllocator<pair<*const PendingAssessment, i32>>;

pub type ZoneAllocatorPropertyAccessTarget = ZoneAllocator<pair<PropertyAccessTarget, PropertyAccessInfo>>;

pub type ZoneAllocatorRpoNumberPairBlockAssessments = ZoneAllocator<pair<RpoNumber, *mut BlockAssessments>>;

pub type ZoneAllocatorRpoNumberPairDelayedAssessments = ZoneAllocator<pair<RpoNumber, *mut DelayedAssessments>>;

pub type ZoneAllocatorVariable = ZoneAllocator<pair<Variable, *mut Node>>;

pub type ZoneAllocatorAllocateOpAllocateOp = ZoneAllocator<pair<*const AllocateOp, *const AllocateOp>>;

pub type ZoneAllocatorAllocateOpU32 = ZoneAllocator<pair<*const AllocateOp, u32>>;

pub type ZoneAllocatorBlockPtrPairIterationCount = ZoneAllocator<pair<*const Block, IterationCount>>;

pub type ZoneAllocatorBlockPtrPairLoopInfo = ZoneAllocator<pair<*const Block, LoopFinderLoopInfo>>;

pub type ZoneAllocatorLoadOp = ZoneAllocator<pair<*const LoadOp, *const Simd128ReplaceLaneOp>>;

pub type ZoneAllocatorMemoryAddress = ZoneAllocator<pair<MemoryAddress, SnapshotTableKeyKeyDataOpIndex>>;

pub type ZoneAllocatorOpIndexPairUsize = ZoneAllocator<pair<OpIndex, usize>>;

pub type ZoneAllocatorOpIndexPairBaseData = ZoneAllocator<pair<OpIndex, BaseData>>;

pub type ZoneAllocatorOpIndexPairBlockIndex = ZoneAllocator<pair<OpIndex, BlockIndex>>;

pub type ZoneAllocatorOpIndexPairPackNode = ZoneAllocator<pair<OpIndex, *mut PackNode>>;

pub type ZoneAllocatorOpIndexPairStringEscapeAnalysisReducerDeduplicator =
    ZoneAllocator<pair<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator>>;

pub type ZoneAllocatorOpIndexPairBaseData_2 = ZoneAllocator<pair<OpIndex, wasm_load_elimination_reducer::BaseData>>;

pub type ZoneAllocatorOpIndexPairValueType = ZoneAllocator<pair<OpIndex, ValueType>>;

pub type ZoneAllocatorSimd128ReplaceLaneOp = ZoneAllocator<pair<*const Simd128ReplaceLaneOp, OpIndex>>;

pub type ZoneAllocatorWasmMemoryAddress = ZoneAllocator<pair<WasmMemoryAddress, SnapshotTableKeyKeyDataOpIndex_2>>;

pub type ZoneAllocatorBasicBlockBasicBlock =
    ZoneAllocator<pair<*const maglev_basic_block::BasicBlock, *const maglev_basic_block::BasicBlock>>;

pub type ZoneAllocatorBasicBlockBlock = ZoneAllocator<pair<*const maglev_basic_block::BasicBlock, *mut Block>>;

pub type ZoneAllocatorNodeBase = ZoneAllocator<pair<*const NodeBase, OpIndex>>;

pub type ZoneAllocatorObjectField = ZoneAllocator<pair<ObjectField, SnapshotTableKeyObjectField>>;

pub type ZoneAllocatorZoneObject = ZoneAllocator<pair<*mut ZoneObject, *mut AstNodeSourceRanges>>;

pub type ZoneAllocatorBasicBlockNode = ZoneAllocator<pair<*mut BasicBlock, *mut Node>>;

pub type ZoneAllocatorInstructionOperandPtrPair = ZoneAllocator<pair<*mut InstructionOperand, *mut UsePosition>>;

pub type ZoneAllocatorNodePtrPairBool = ZoneAllocator<pair<*mut Node, bool>>;

pub type ZoneAllocatorNodePtrPairI32 = ZoneAllocator<pair<*mut Node, i32>>;

pub type ZoneAllocatorNodePtrPairFieldInfo = ZoneAllocator<pair<*mut Node, CsaLoadEliminationFieldInfo>>;

pub type ZoneAllocatorNodePtrPairFieldInfo_2 = ZoneAllocator<pair<*mut Node, LoadEliminationFieldInfo>>;

pub type ZoneAllocatorNodePtrPairFieldOrElementValue = ZoneAllocator<pair<*mut Node, FieldOrElementValue>>;

pub type ZoneAllocatorTopLevelLiveRangeChooseOneOfTwoPredecessorStatesDummy =
    ZoneAllocator<pair<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy>>;

pub type ZoneAllocatorTopLevelLiveRangeComputeStateFromManyPredecessorsVote =
    ZoneAllocator<pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>>;

pub type ZoneAllocatorTopLevelLiveRangeI32 = ZoneAllocator<pair<*mut TopLevelLiveRange, i32>>;

pub type ZoneAllocatorTopLevelLiveRangeAllocatedOperand =
    ZoneAllocator<pair<*mut TopLevelLiveRange, *mut AllocatedOperand>>;

pub type ZoneAllocatorBlockPtrPairBlockPhis = ZoneAllocator<pair<*mut Block, BlockPhis>>;

pub type ZoneAllocatorBasicBlockPhi = ZoneAllocator<pair<*mut maglev_basic_block::BasicBlock, *mut ZoneVectorPhi>>;

pub type ZoneAllocatorBasicBlockBasicBlock_2 =
    ZoneAllocator<pair<*mut maglev_basic_block::BasicBlock, *mut maglev_basic_block::BasicBlock>>;

pub type ZoneAllocatorInlinedAllocationPtrPairInlinedAllocation =
    ZoneAllocator<pair<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>>;

pub type ZoneAllocatorInlinedAllocationPtrPairBasicBlock =
    ZoneAllocator<pair<*mut InlinedAllocation, *mut maglev_basic_block::BasicBlock>>;

pub type ZoneAllocatorInlinedAllocationPtrPairCandidateStatus =
    ZoneAllocator<pair<*mut InlinedAllocation, CandidateStatus>>;

pub type ZoneAllocatorLoadTaggedField = ZoneAllocator<pair<*mut LoadTaggedField, *mut ValueNode>>;

pub type ZoneAllocatorPhi = ZoneAllocator<pair<*mut Phi, *mut Phi>>;

pub type ZoneAllocatorValueNodePtrPairField = ZoneAllocator<pair<*mut ValueNode, Field>>;

pub type ZoneAllocatorValueNodePtrPairIsize = ZoneAllocator<pair<*mut ValueNode, isize>>;

pub type ZoneAllocatorValueNodePtrPairBasicBlock =
    ZoneAllocator<pair<*mut ValueNode, *mut maglev_basic_block::BasicBlock>>;

pub type ZoneAllocatorValueNodePtrPairBoundsCheckInfo = ZoneAllocator<pair<*mut ValueNode, BoundsCheckInfo>>;

pub type ZoneAllocatorValueNodePtrPairRange = ZoneAllocator<pair<*mut ValueNode, Range>>;

pub type ZoneAllocatorValueNodePtrPairValueNode = ZoneAllocator<pair<*mut ValueNode, *mut ValueNode>>;

pub type ZoneAllocatorValueNodePtrTuple = ZoneAllocator<tuple_2<*mut ValueNode, i32>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorSnapshotDataPtr = ZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorSnapshotData = ZoneAllocator<SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorSnapshotDataPtr_2 =
    ZoneAllocator<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorSnapshotData_2 =
    ZoneAllocator<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

pub type ZoneAllocatorSnapshotDataPtr_3 = ZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

pub type ZoneAllocatorSnapshotData_3 = ZoneAllocator<SnapshotTableSnapshotData<OpIndex, KeyData>>;

pub type ZoneAllocatorSnapshotDataPtr_4 = ZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

pub type ZoneAllocatorSnapshotData_4 = ZoneAllocator<SnapshotTableSnapshotData<OpIndex, VariableData>>;

pub type ZoneAllocatorSnapshotDataPtr_5 =
    ZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type ZoneAllocatorSnapshotData_5 =
    ZoneAllocator<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type ZoneAllocatorSnapshotDataPtr_6 =
    ZoneAllocator<*mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneAllocatorSnapshotData_6 =
    ZoneAllocator<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneAllocatorSnapshotDataPtr_7 = ZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

pub type ZoneAllocatorSnapshotData_7 = ZoneAllocator<SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorBoolSnapshotTableEntryPtr = ZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorBoolSnapshotTableEntry = ZoneAllocator<SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorI32SnapshotTableEntryPtr =
    ZoneAllocator<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "unittests")]
pub type ZoneAllocatorI32SnapshotTableEntry =
    ZoneAllocator<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

pub type ZoneAllocatorOpIndexSnapshotTableEntryPtr = ZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>;

pub type ZoneAllocatorOpIndexSnapshotTableEntryKeyData = ZoneAllocator<SnapshotTableEntry<OpIndex, KeyData>>;

pub type ZoneAllocatorOpIndexSnapshotTableEntryPtr_2 = ZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>;

pub type ZoneAllocatorOpIndexSnapshotTableEntryVariableData = ZoneAllocator<SnapshotTableEntry<OpIndex, VariableData>>;

pub type ZoneAllocatorOpIndexSnapshotTableEntryPtr_3 =
    ZoneAllocator<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type ZoneAllocatorOpIndexSnapshotTableEntryKeyData_2 =
    ZoneAllocator<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type ZoneAllocatorStoreObservabilitySnapshotTableEntryPtr =
    ZoneAllocator<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneAllocatorStoreObservabilitySnapshotTableEntry =
    ZoneAllocator<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type ZoneAllocatorValueNodePtrSnapshotTableEntryPtr =
    ZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

pub type ZoneAllocatorValueNodePtrSnapshotTableEntry = ZoneAllocator<SnapshotTableEntry<*mut ValueNode, ObjectField>>;

impl<T: Copy> ZoneAllocator<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_other<U: Copy>(other: ZoneAllocator<U>) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut T { Zone::allocate_array::<T>((*this).zone, length) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.zone == other.zone }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone }
}

impl ZoneAllocator<bool> {
    #[inline]
    pub unsafe fn allocate_bool(this: *mut Self, length: usize) -> *mut bool {
        Zone::allocate_array_2::<bool>((*this).zone, length)
    }
}

impl<T: Copy> New<*mut Zone, false, (), (), (), false> for ZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { ZoneAllocator::<T>::new(zone) }
}

impl<U: Copy, T: Copy> code_memory_access::New<ZoneAllocator<U>, U> for ZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(other: ZoneAllocator<U>) -> Self { ZoneAllocator::<T>::from_other::<U>(other) }
}

impl<T: Copy> Allocate<T> for ZoneAllocator<T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut T { ZoneAllocator::<T>::allocate(this, length) }
}

/// A recycling zone allocator maintains a free list of deallocated chunks
/// to reuse on subsequent allocations. The free list management is purposely
/// very simple and works best for data-structures which regularly allocate and
/// free blocks of similar sized memory (such as std::deque).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator<T> {
    pub base: ZoneAllocator<T>,
    pub free_list: *mut RecyclingZoneAllocatorFreeBlock<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type RecyclingZoneAllocatorPendingAssessmentPtrPairPtr =
    RecyclingZoneAllocator<*mut pair<*const PendingAssessment, i32>>;

pub type RecyclingZoneAllocatorPendingAssessmentPtrPair = RecyclingZoneAllocator<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorSnapshotDataPtr =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorSnapshotData = RecyclingZoneAllocator<SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorSnapshotDataPtr_2 =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorSnapshotData_2 =
    RecyclingZoneAllocator<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

pub type RecyclingZoneAllocatorSnapshotDataPtr_3 =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorSnapshotData_3 = RecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorSnapshotDataPtr_4 =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorSnapshotData_4 =
    RecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorSnapshotDataPtr_5 =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorSnapshotData_5 =
    RecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorSnapshotDataPtr_6 =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorSnapshotData_6 =
    RecyclingZoneAllocator<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorSnapshotDataPtr_7 =
    RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

pub type RecyclingZoneAllocatorSnapshotData_7 =
    RecyclingZoneAllocator<SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorBoolSnapshotTableEntryPtr =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorBoolSnapshotTableEntry =
    RecyclingZoneAllocator<SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorI32SnapshotTableEntryPtr =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorI32SnapshotTableEntry =
    RecyclingZoneAllocator<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

pub type RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorOpIndexSnapshotTableEntryKeyData =
    RecyclingZoneAllocator<SnapshotTableEntry<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr_2 =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorOpIndexSnapshotTableEntryVariableData =
    RecyclingZoneAllocator<SnapshotTableEntry<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorOpIndexSnapshotTableEntryPtr_3 =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorOpIndexSnapshotTableEntryKeyData_2 =
    RecyclingZoneAllocator<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorStoreObservabilitySnapshotTableEntryPtr =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorStoreObservabilitySnapshotTableEntry =
    RecyclingZoneAllocator<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorValueNodePtrSnapshotTableEntryPtr =
    RecyclingZoneAllocator<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

pub type RecyclingZoneAllocatorValueNodePtrSnapshotTableEntry =
    RecyclingZoneAllocator<SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocatorFreeBlock<T> {
    pub next: *mut RecyclingZoneAllocatorFreeBlock<T>,
    pub size: usize,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RecyclingZoneAllocator<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator::<T>::new(zone),
            free_list: std::ptr::null_mut::<RecyclingZoneAllocatorFreeBlock<T>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_recycling_zone_allocator<U: Copy>(other: RecyclingZoneAllocator<U>) -> Self {
        Self {
            base: ZoneAllocator::<T>::from_other::<U>(other.base),
            free_list: std::ptr::null_mut::<RecyclingZoneAllocatorFreeBlock<T>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut T {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list.is_null() && (*(*this).free_list).size >= n {
            let return_val = (*this).free_list as *mut T;
            (*this).free_list = (*(*this).free_list).next;
            return return_val;
        }
        ZoneAllocator::<T>::allocate(this as *mut ZoneAllocator<T>, n)
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut T, n: usize) {
        if size_of::<T>().wrapping_mul(n) < size_of::<RecyclingZoneAllocatorFreeBlock<T>>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list.is_null() || (*(*this).free_list).size <= n {
            // Store the free-list within the block being deallocated.
            let new_free_block = p as *mut RecyclingZoneAllocatorFreeBlock<T>;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list;
            (*this).free_list = new_free_block;
        }
    }
}

impl<T: Copy> New<*mut Zone, false, (), (), (), false> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { RecyclingZoneAllocator::<T>::new(zone) }
}

impl<U: Copy, T: Copy> code_memory_access::New<RecyclingZoneAllocator<U>, U> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(other: RecyclingZoneAllocator<U>) -> Self {
        RecyclingZoneAllocator::<T>::from_recycling_zone_allocator::<U>(other)
    }
}

impl<T: Copy> Allocate<T> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut T { RecyclingZoneAllocator::<T>::allocate(this, n) }
}

impl<T: Copy> Deallocate<T> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn deallocate(this: *mut Self, p: *mut T, n: usize) { RecyclingZoneAllocator::<T>::deallocate(this, p, n) }
}

pub type RecyclingZoneAllocatorFreeBlockPendingAssessmentPtrPairPtr =
    RecyclingZoneAllocatorFreeBlock<*mut pair<*const PendingAssessment, i32>>;

pub type RecyclingZoneAllocatorFreeBlockPendingAssessmentPtrPair =
    RecyclingZoneAllocatorFreeBlock<pair<*const PendingAssessment, i32>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockSnapshotData =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr_2 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockSnapshotData_2 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr_3 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotData_3 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr_4 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotData_4 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr_5 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotData_5 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr_6 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotData_6 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotDataPtr_7 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

pub type RecyclingZoneAllocatorFreeBlockSnapshotData_7 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableSnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockBoolSnapshotTableEntryPtr =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockBoolSnapshotTableEntry =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockI32SnapshotTableEntryPtr =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

#[cfg(feature = "unittests")]
pub type RecyclingZoneAllocatorFreeBlockI32SnapshotTableEntry =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>>;

pub type RecyclingZoneAllocatorFreeBlockOpIndexSnapshotTableEntryPtr =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockOpIndexSnapshotTableEntryKeyData =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<OpIndex, KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockOpIndexSnapshotTableEntryPtr_2 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorFreeBlockOpIndexSnapshotTableEntryVariableData =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<OpIndex, VariableData>>;

pub type RecyclingZoneAllocatorFreeBlockOpIndexSnapshotTableEntryPtr_3 =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockOpIndexSnapshotTableEntryKeyData_2 =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>>;

pub type RecyclingZoneAllocatorFreeBlockStoreObservabilitySnapshotTableEntryPtr =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorFreeBlockStoreObservabilitySnapshotTableEntry =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>>;

pub type RecyclingZoneAllocatorFreeBlockValueNodePtrSnapshotTableEntryPtr =
    RecyclingZoneAllocatorFreeBlock<*mut SnapshotTableEntry<*mut ValueNode, ObjectField>>;

pub type RecyclingZoneAllocatorFreeBlockValueNodePtrSnapshotTableEntry =
    RecyclingZoneAllocatorFreeBlock<SnapshotTableEntry<*mut ValueNode, ObjectField>>;

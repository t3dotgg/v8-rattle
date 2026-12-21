// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::{list, tree};
use crate::lib::algorithm::{equal_with_last2, lexicographical_compare};
use crate::lib::array::array;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::forward_list::{ForwardListBaseSourceTextModule, forward_list};
use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::HashTableZoneAllocator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::list::{__list_imp_2, __list_node, list_2};
use crate::lib::map::{
    MapBoundsCheckInfo, MapI32I32ZoneAllocator, MapNodePersistentMapNodeFieldOrElementValue, MapPairZoneAllocator,
    MultimapSourceTextModuleDescriptorEntry, __map_value_compare,
};
use crate::lib::optional::{OptionalVariable, optional_3};
use crate::lib::queue::{priority_queue, queue};
use crate::lib::set::{SetBlock, set};
use crate::lib::stack::{NewMove, stack};
use crate::lib::tree::{AssignValue, CopyConstructTree, __tree_2, __tree_node, __tree_node_2};
use crate::lib::tuple::{tuple, tuple_3};
use crate::lib::unordered_map::{UnorderedMapNodeValueNode, UnorderedMapPairZoneAllocator};
use crate::lib::unordered_set::unordered_set;
use crate::lib::utility::{pair, swap_mut};
use crate::opaque::__value_type;
use crate::src::ast::ast::{ConditionalChainEntry, Expression, NaryOperationEntry};
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstModuleRequest, AstRawStringComparer, ModuleRequestComparer};
use crate::src::base::iterator;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::hashing::hash;
use crate::src::base::intrusive_set::IntrusiveSet;
use crate::src::base::logging::{check, unimplemented};
use crate::src::base::memcopy::{mem_copy, mem_move};
use crate::src::base::small_map::{
    SmallMapChooseOneOfTwoPredecessorStatesDummy, SmallMapI32TopLevelLiveRange, SmallMapMigrateMovesDummy, SmallMap_2,
    SmallMap_3,
};
use crate::src::base::small_vector::{AssignMove, NewWithObject, Resize_2, SmallVector, SmallVectorZoneAllocator};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::label::Label;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::maglev_safepoint_table::MaglevSafepointTableBuilderEntryBuilder;
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position::{SourcePosition, WasmInliningPosition};
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::escape_analysis;
use crate::src::compiler::access_info::{ElementAccessInfo, PropertyAccessInfo};
use crate::src::compiler::backend::code_generator::{
    CodeGeneratorHandlerInfo, EffectHandlerInfo, TurbolizerInstructionStartInfo,
};
use crate::src::compiler::backend::instruction::{
    Constant, DeoptimizationEntry, Instruction, InstructionBlock, InstructionOperand, ParallelMove, ReferenceMap,
    RpoNumber, StateValueDescriptor,
};
use crate::src::compiler::backend::instruction_selector::{InstructionSelectorSum, PushParameter};
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ActiveLiveRange, BlockStart, ChooseOneOfTwoPredecessorStatesDummy, ComputeStateFromManyPredecessorsVote,
    DelayedInsertionMapCompare, DelayedReference, InactiveLiveRange, TopLevelLiveRange, TopLevelLiveRangeComparator,
    UseInterval,
};
use crate::src::compiler::backend::register_allocator_verifier::{
    InstructionConstraint, OperandAsKeyLess, PendingAssessment,
};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::bytecode_analysis::{LoopInfo, LoopStackEntry, ResumeJumpTarget};
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
use crate::src::compiler::code_assembler::{CodeAssemblerVariable, CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::control_equivalence::DFSStackEntry;
use crate::src::compiler::control_path_state::ControlPathState;
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
use crate::src::compiler::functional_list::FunctionalList;
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
use crate::src::compiler::heap_refs::{MapRef, OptionalObjectRef};
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
use crate::src::compiler::load_elimination::TransitionElementsKindInfo;
use crate::src::compiler::loop_analysis::{LoopTreeLoop, TempLoopInfo};
use crate::src::compiler::loop_variable_optimizer::{InductionVariableBound, LoopVariableOptimizerConstraint};
use crate::src::compiler::node::{Node, UsesConstIterator};
use crate::src::compiler::node_origin_table::NodeOrigin;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::scheduler::{SchedulerData, SpecialRPONumbererLoopInfo, SpecialRPONumbererSpecialRPOStackFrame};
use crate::src::compiler::simplified_lowering::{RepresentationSelectorNodeInfo, RepresentationSelectorNodeState};
use crate::src::compiler::simplified_lowering_verifier::PerNodeData;
use crate::src::compiler::turboshaft::late_load_elimination_reducer;
use crate::src::compiler::turboshaft::analyzer_iterator::StackNode;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
use crate::src::compiler::turboshaft::copying_phase::BlockToClone;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    TurboshaftSpecialRPONumbererLoopInfo, TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducerMachineOptimizationReducer, MapMaskAndOr, MemoryAddress,
};
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_finder::BlockCmp;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, LoadOp, Operation, Simd128ReplaceLaneOp, StoreOp, SwitchOpCase,
};
use crate::src::compiler::turboshaft::representations::MaybeRegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::sidetable::Resize;
use crate::src::compiler::turboshaft::snapshot_table::{
    Key, LogEntry, MaybeSnapshot, NoKeyData, SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableKey,
    SnapshotTableKeyOpIndex, SnapshotTableKeyOpIndex_2, SnapshotTableKeyStoreObservability, SnapshotTableSnapshot,
    Variable,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::{
    ElidedStringPart, StringEscapeAnalysisReducerDeduplicator,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::GetActiveLoopVariablesIndex;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, OffsetListTraits, WasmMemoryAddress};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::{PackNode, ShufflePackNode, StoreInfoCompare, StoreLoadInfo};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{DemandState, MultiUserBits, ShuffleWindow};
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::deoptimizer::frame_translation_builder::{
    FrameTranslationBuilderInstruction, SignedOperand, UnsignedOperand,
};
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
use crate::src::handles::handles::{Handle, HandleEqualTo, HandleHash, Handle_2};
use crate::src::interpreter::bytecode_generator::{DeferredCommandsEntry, SlotKind};
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilderEntry;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilderEntry;
use crate::src::maglev::{maglev_basic_block, maglev_ir};
use crate::src::maglev::maglev_graph::{MaglevCallSiteInfoCompare, MaglevLoopPeelInfo};
use crate::src::maglev::maglev_graph_builder::{HandlerTableEntry, MaglevCallSiteInfo, MergeStatePtr};
use crate::src::maglev::maglev_ir::{
    DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode, VirtualObject,
};
use crate::src::maglev::maglev_kna_processor::OpenLoop;
use crate::src::maglev::maglev_loop_peeler::{ExitEdge, PhiRewire};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
use crate::src::maglev::maglev_regalloc::BlockPatch;
use crate::src::maglev::turbolev_branch_threading::BranchThreaderUse;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, EscapeAnalysisDataLoopHeader, ObjectField};
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::fixed_primitive_array::FixedUInt16Array;
use crate::src::objects::module::{InState, InState2, ModuleHash, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, CharacterRange, Tree};
use crate::src::regexp::regexp_compiler::WorkItem;
use crate::src::regexp::regexp_parser::{CaptureNameLess, ParseMode};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompilerHandlerInfo, MovableLabel, SpilledRegistersForInspectionEntry,
};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module::TypeDefinition;
use crate::src::wasm::wasm_module_builder::{
    DirectCallIndex, WasmElemSegmentEntry, WasmElemSegmentEntryKind, WasmFunctionImport, WasmGlobalImport,
    WasmModuleBuilderRecGroup, WasmModuleBuilderWasmDataSegment, WasmModuleBuilderWasmElemSegment,
    WasmModuleBuilderWasmExport, WasmModuleBuilderWasmGlobal, WasmModuleBuilderWasmMemory, WasmModuleBuilderWasmTable,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapBasicBlockBasicBlock, FlatHashMapBlockIndex, FlatHashMapPolicy, flat_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{POf, Value_2, raw_hash_set};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceMachineLoweringReducer,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, AssemblerOpInterfaceSelectLoweringReducer,
    AssemblerOpInterfaceStoreStoreEliminationReducer, AssemblerOpInterfaceValueNumberingReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::unique_ptr_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::Destroy_4;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tree::{__tree_deleter, __tree_node_destructor};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector<T> {
    pub zone: Ptr<Zone>,
    pub data: Ptr<T>,
    pub end: Ptr<T>,
    pub capacity: Ptr<T>,
}

pub type IntVector = ZoneVector<i32>;

pub type BasicBlockVector = ZoneVector<Ptr<BasicBlock>>;

pub type CodeAssemblerVariableList = ZoneVector<Ptr<CodeAssemblerVariable>>;

pub type DeoptimizationVector = ZoneVector<DeoptimizationEntry>;

pub type Instructions = ZoneVector<Ptr<Instruction>>;

pub type InstructionBlocks = ZoneVector<Ptr<InstructionBlock>>;

pub type InstructionOperandVector = ZoneVector<InstructionOperand>;

pub type NodeVector = ZoneVector<Ptr<Node>>;

pub type ReferenceMaps = ZoneVector<Ptr<ReferenceMap>>;

#[cfg(feature = "unittests")]
pub type ZoneVectorBlockToClone = ZoneVector<
    BlockToClone<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

pub type ZoneVectorBlockToClone_2 = ZoneVector<
    BlockToClone<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

pub type ZoneVectorBlockToClone_3 = ZoneVector<
    BlockToClone<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >,
>;

pub type ZoneVectorBlockToClone_4 = ZoneVector<
    BlockToClone<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type ZoneVectorBlockToClone_5 = ZoneVector<
    BlockToClone<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

pub type ZoneVectorLayeredHashMapEntry = ZoneVector<
    Ptr<
        LayeredHashMapEntry<
            KnownCondition<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
            >,
        >,
    >,
>;

pub type ZoneVectorLayeredHashMapEntry_2 = ZoneVector<
    Ptr<
        LayeredHashMapEntry<
            KnownCondition<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneVectorLayeredHashMapEntry_3 = ZoneVector<
    Ptr<
        LayeredHashMapEntry<
            KnownCondition<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >,
        >,
    >,
>;

pub type ZoneVectorLogEntry = ZoneVector<LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

pub type MaglevPeelableLoops = ZoneVector<MaglevLoopPeelInfo>;

impl<T: Copy> ZoneVector<T> {
    /// Constructs an empty vector.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self { zone, data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null() }
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// constructed via the default constructor.
    #[inline]
    pub unsafe fn with_size_usize_zone_2(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<T>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, rt::zeroed::<T>());
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// having the value {def}.
    #[inline]
    pub unsafe fn with_size_and_def(size: usize, def: T, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<T>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, def);
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with the contents of the given
    /// initializer list.
    #[inline]
    pub unsafe fn with_list(list: initializer_list<T>, zone: Ptr<Zone>) -> Self {
        let mut this = Self { zone, data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null() };
        let size = list.size();
        if size > 0 {
            this.data = zone.allocate_array::<T>(size);
            this.copy_to_new_storage_src(this.data, list.begin(), list.end());
        } else {
            this.data = Ptr::null();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    /// Constructs a new vector and fills it with the contents of the range
    /// [first, last).
    #[inline]
    pub unsafe fn with_first(mut first: Ptr<T>, last: Ptr<T>, zone: Ptr<Zone>) -> Self {
        let mut this = Self { zone, data: Ptr::null(), end: Ptr::null(), capacity: Ptr::null() };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 { zone.allocate_array::<T>(size) } else { Ptr::null() };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        // DCHECK_EQ(first, last);
        this
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        Self: Assign,
    {
        self.m().zone = other.zone;
        self.m().data = Ptr::null();
        self.m().end = Ptr::null();
        self.m().capacity = Ptr::null();
        <Self as Assign>::assign(self, other);
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().zone = Ptr::null();
        self.m().data = Ptr::null();
        self.m().end = Ptr::null();
        self.m().capacity = Ptr::null();
        self.assign_move(other);
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn assign_other(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let dst = self.data;
            let size = other.size();
            if size != 0 {
                mem_copy(dst.cast(), src.cast(), size.wrapping_mul(size_of::<T>()));
            }
            self.m().end = dst.add(size);
        } else {
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<T>(new_cap);
                self.copy_to_new_storage_src(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // DCHECK_NE(this, &other);
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if self.zone.is_null() {
            self.m().zone = other.zone;
            // DCHECK_EQ(zone, other.zone);
        }
        if !self.data.is_null() {}
        self.m().data = other.data;
        self.m().end = other.end;
        self.m().capacity = other.capacity;
        // {other.zone} may stay.
        other.m().capacity = Ptr::null();
        other.m().end = Ptr::null();
        other.m().data = other.end;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, new_size: usize, value: Ptr<T>)
    where
        Self: CopyingOverwrite<T> + MoveToNewStoragePhiRewire<T>,
    {
        if self.capacity() >= new_size {
            let new_end = self.data.add(new_size);
            let assignable = self.data.add(self.size().min(new_size));
            let mut p = self.data;
            while p < assignable {
                <Self as CopyingOverwrite<T>>::copying_overwrite(self, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                self.copy_to_new_storage(p, value);
                p = p.add(1);
            }
            self.m().end = new_end;
        } else {
            self.clear();
            self.ensure_capacity(new_size);
            let new_end = self.data.add(new_size);
            let mut p = self.data;
            while p < new_end {
                self.emplace_at(p, *value);
                p = p.add(1);
            }
            self.m().end = new_end;
        }
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { rt::ptr_diff(self.end, self.data) as usize }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.end == self.data }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { rt::ptr_diff(self.capacity, self.data) as usize }

    #[inline]
    pub unsafe fn reserve(&self, new_cap: usize)
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        self.ensure_capacity(new_cap);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.data }

    #[inline]
    // DCHECK_LT(pos, size());
    pub unsafe fn at_mut(&self, pos: usize) -> Ptr<T> { self.data.add(pos) }

    #[inline]
    pub unsafe fn index_mut(&self, pos: usize) -> Ptr<T> { self.at_mut(pos) }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn front_mut(&self) -> Ptr<T> { self.data }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn front(&self) -> Ptr<T> { self.data }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn back_mut(&self) -> Ptr<T> { self.end.sub(1) }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<T> { self.data }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T> { self.data }

    #[inline]
    pub unsafe fn cbegin(&self) -> Ptr<T> { self.data }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<T> { self.end }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<T> { self.end }

    #[inline]
    pub unsafe fn cend(&self) -> Ptr<T> { self.end }

    #[inline]
    pub unsafe fn rbegin_mut(&self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.end_mut()) }

    #[inline]
    pub unsafe fn rend_mut(&self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.begin_mut()) }

    #[inline]
    pub unsafe fn push_back_copy(&self, value: Ptr<T>)
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        self.ensure_one_more_capacity();
        self.emplace_at(
            {
                let v = self.end;
                self.m().end = v.add(1);
                v
            },
            *value,
        );
    }

    #[inline]
    pub unsafe fn push_back(&self, value: Ptr<T>)
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        self.emplace_back(value);
    }

    #[inline]
    pub unsafe fn emplace_back(&self, args: Ptr<T>) -> Ptr<T>
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref<U: Copy>(&self, args: Ptr<U>) -> Ptr<T>
    where
        Self: MoveToNewStoragePhiRewire<T>,
        T: NewWithZone<U, false, (), (), (), false>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, <T as NewWithZone<U, false, (), (), (), false>>::new(*args));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_4<U: Copy, V: Copy>(&self, args: Ptr<U>, args_2: Ptr<V>) -> Ptr<T>
    where
        Self: MoveToNewStoragePhiRewire<T>,
        T: NewWithKind<U, V>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, <T as NewWithKind<U, V>>::new(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn insert(&self, pos: Ptr<T>, first: Ptr<T>, last: Ptr<T>) -> Ptr<T> {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion_2(pos, count, assignable.p());
        mem_copy(position.cast(), first.cast(), count.wrapping_mul(size_of::<T>()));
        position
    }

    #[inline]
    pub unsafe fn new_capacity(&self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if self.data == self.capacity { MIN_CAPACITY } else { self.capacity().wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity(&self)
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        if self.end < self.capacity {
            return;
        }
        self.grow(self.capacity().wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity(&self, minimum: usize)
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        if minimum <= self.capacity() {
            return;
        }
        self.grow(minimum);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage(&self, dst: Ptr<T>, src: Ptr<T>) { self.emplace_at(dst, *src); }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_ptr(&self, dst: Ptr<T>, src: Ptr<T>) { self.emplace_at(dst, *src); }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src(&self, dst: Ptr<T>, src: Ptr<T>, src_end: Ptr<T>) {
        mem_copy(dst.cast(), src.cast(), (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<T>()));
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end(&self, dst: Ptr<T>, src: Ptr<T>, src_end: Ptr<T>) {
        mem_copy(dst.cast(), src.cast(), (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<T>()));
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_ptr(&self, mut dst: Ptr<T>, mut src: Ptr<T>, src_end: Ptr<T>)
    where
        Self: MoveToNewStorage<T>,
    {
        while src < src_end {
            <Self as MoveToNewStorage<T>>::move_to_new_storage(self, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(never)]
    pub unsafe fn grow(&self, minimum: usize)
    where
        Self: MoveToNewStoragePhiRewire<T>,
    {
        let old_data = self.data;
        let old_end = self.end;
        let old_size = self.size();
        let new_capacity = self.new_capacity(minimum);
        self.m().data = self.zone.allocate_array::<T>(new_capacity);
        self.m().end = self.data.add(old_size);
        if !old_data.is_null() {
            <Self as MoveToNewStoragePhiRewire<T>>::move_to_new_storage(self, self.data, old_data, old_end);
        }
        self.m().capacity = self.data.add(new_capacity);
    }

    #[inline]
    pub unsafe fn emplace_at(&self, target: Ptr<T>, value: T) { rt::new_at(target, value); }
}

impl ZoneVector<bool> {
    #[inline]
    pub unsafe fn with_size_bool(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<bool>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, false);
            p = p.add(1);
        }
        this
    }
}

impl<T: Copy> ZoneVector<Ptr<T>> {
    #[inline]
    pub unsafe fn with_size_usize_zone(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<Ptr<T>>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, Ptr::null());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_usize(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, Ptr::null());
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<Ptr<Ptr<T>>> { make_reverse_iterator(self.end()) }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<Ptr<Ptr<T>>> { make_reverse_iterator(self.begin()) }
}

impl IntVector {
    #[inline]
    pub unsafe fn with_size_i32(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<i32>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_i32(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, 0);
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn crbegin(&self) -> reverse_iterator<Ptr<i32>> { make_reverse_iterator(self.cend()) }

    #[inline]
    pub unsafe fn crend(&self) -> reverse_iterator<Ptr<i32>> { make_reverse_iterator(self.cbegin()) }
}

impl<A0: Copy> ZoneVector<A0> {
    #[inline]
    pub unsafe fn with_size(size: usize, zone: Ptr<Zone>) -> Self
    where
        A0: v8_maybe::New,
    {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<A0>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, <A0 as v8_maybe::New>::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_usize_2(&self, new_size: usize)
    where
        Self: MoveToNewStoragePhiRewire<A0>,
    {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, rt::zeroed::<A0>());
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn resize(&self, new_size: usize)
    where
        A0: v8_maybe::New,
        Self: MoveToNewStoragePhiRewire<A0>,
    {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, <A0 as v8_maybe::New>::new());
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn resize_with_value(&self, new_size: usize, value: Ptr<A0>)
    where
        Self: MoveToNewStoragePhiRewire<A0>,
    {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, *value);
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn clear(&self) { self.m().end = self.data; }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<A0> { self.data }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    // DCHECK_LT(pos, size());
    pub unsafe fn at(&self, pos: usize) -> Ptr<A0> { self.data.add(pos) }

    #[inline]
    pub unsafe fn index(&self, pos: usize) -> Ptr<A0> { self.at(pos) }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn back(&self) -> Ptr<A0> { self.end.sub(1) }

    #[inline]
    pub unsafe fn pop_back(&self) {
        // DCHECK_GT(end, data);
        self.m().end = self.end.sub(1);
    }

    #[inline]
    pub unsafe fn emplace_back_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        args: Ptr<T>,
        args_2: Ptr<U>,
        args_3: Ptr<V>,
        args_4: Ptr<W>,
    ) -> Ptr<A0>
    where
        Self: MoveToNewStoragePhiRewire<A0>,
        A0: NewWithSig<T, U, V, W>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, <A0 as NewWithSig<T, U, V, W>>::new(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn insert_ptr(&self, pos: Ptr<A0>, count: usize, value: Ptr<A0>) -> Ptr<A0>
    where
        Self: CopyingOverwrite<A0>,
    {
        let mut assignable: usize = 0;
        let position = self.prepare_for_insertion_2(pos, count, assignable.p());
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            <Self as CopyingOverwrite<A0>>::copying_overwrite(self, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            self.emplace_at(dst, *value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase(&self, pos: Ptr<A0>) -> Ptr<A0>
    where
        Self: Erase<A0>,
    {
        // DCHECK(data <= pos && pos <= end());
        if pos == self.end_mut() {
            return pos;
        }
        <Self as Erase<A0>>::erase(self, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_with_last(&self, first: Ptr<A0>, last: Ptr<A0>) -> Ptr<A0>
    where
        Self: Erase<A0>,
    {
        // DCHECK(data <= first && first <= last && last <= end());
        if first == last {
            return first;
        }
        <Self as Erase<A0>>::erase(self, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage(&self, dst: Ptr<A0>, src: Ptr<A0>)
    where
        Self: EmplaceAt<A0>,
    {
        <Self as EmplaceAt<A0>>::emplace_at(self, dst, src);
    }

    #[inline(always)]
    pub unsafe fn copying_overwrite(&self, dst: Ptr<A0>, src: Ptr<A0>) { *dst.m() = *src; }

    #[inline(always)]
    pub unsafe fn moving_overwrite(&self, dst: Ptr<A0>, src: Ptr<A0>)
    where
        Self: CopyingOverwrite<A0>,
    {
        <Self as CopyingOverwrite<A0>>::copying_overwrite(self, dst, src);
    }

    #[inline(always)]
    pub unsafe fn copying_overwrite_with_src_end(&self, mut dst: Ptr<A0>, mut src: Ptr<A0>, src_end: Ptr<A0>)
    where
        Self: CopyingOverwrite<A0>,
    {
        while src < src_end {
            <Self as CopyingOverwrite<A0>>::copying_overwrite(self, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn moving_overwrite_with_src_end(&self, mut dst: Ptr<A0>, mut src: Ptr<A0>, src_end: Ptr<A0>)
    where
        Self: MovingOverwrite<A0>,
    {
        while src < src_end {
            <Self as MovingOverwrite<A0>>::moving_overwrite(self, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn moving_overwrite_with_src_end_2(&self, dst: Ptr<A0>, src: Ptr<A0>, src_end: Ptr<A0>) {
        mem_move(dst.cast(), src.cast(), (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<A0>()));
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_2(&self, pos: Ptr<A0>, count: usize, assignable: Ptr<usize>) -> Ptr<A0> {
        // DCHECK(data <= pos && pos <= end);
        check!(usize::MAX.wrapping_sub(self.size()) >= count, c"std::numeric_limits<size_t>::max() - size() >= count");
        let index = rt::ptr_diff(pos, self.data) as usize;
        let to_shift = rt::ptr_diff(self.end_mut(), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
        if self.capacity() < self.size().wrapping_add(count) {
            *assignable.m() = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = self.data;
            let old_end = self.end;
            let old_size = self.size();
            let new_capacity = self.new_capacity(old_size.wrapping_add(count));
            self.m().data = self.zone.allocate_array::<A0>(new_capacity);
            self.m().end = self.data.add(old_size).add(count);
            if !old_data.is_null() {
                self.move_to_new_storage_with_src_end(self.data, old_data, pos);
                self.move_to_new_storage_with_src_end(self.data.add(index).add(count), pos, old_end);
            }
            self.m().capacity = self.data.add(new_capacity);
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
            *assignable.m() = assignable_slots;
            if to_shift > 0 {
                // Add V8_ASSUME to silence gcc null check warning.
                rt::memmove(
                    pos.add(count).cast::<rt::c_void>(),
                    pos.cast::<rt::c_void>(),
                    to_shift.wrapping_mul(size_of::<A0>()),
                );
            }
            self.m().end = self.end.add(count);
            return self.data.add(index);
        }
        self.data.add(index)
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(&self, pos: Ptr<A0>, count: usize, assignable: Ptr<usize>) -> Ptr<A0>
    where
        Self: MoveToNewStoragePhiRewire<A0> + MoveToNewStorage<A0> + MovingOverwrite<A0>,
    {
        // DCHECK(data <= pos && pos <= end);
        check!(usize::MAX.wrapping_sub(self.size()) >= count, c"std::numeric_limits<size_t>::max() - size() >= count");
        let index = rt::ptr_diff(pos, self.data) as usize;
        let to_shift = rt::ptr_diff(self.end_mut(), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
        if self.capacity() < self.size().wrapping_add(count) {
            *assignable.m() = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = self.data;
            let old_end = self.end;
            let old_size = self.size();
            let new_capacity = self.new_capacity(old_size.wrapping_add(count));
            self.m().data = self.zone.allocate_array::<A0>(new_capacity);
            self.m().end = self.data.add(old_size).add(count);
            if !old_data.is_null() {
                <Self as MoveToNewStoragePhiRewire<A0>>::move_to_new_storage(self, self.data, old_data, pos);
                <Self as MoveToNewStoragePhiRewire<A0>>::move_to_new_storage(
                    self,
                    self.data.add(index).add(count),
                    pos,
                    old_end,
                );
            }
            self.m().capacity = self.data.add(new_capacity);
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
            *assignable.m() = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst = self.end.add(count);
            let mut src = self.end;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                <Self as MoveToNewStorage<A0>>::move_to_new_storage(self, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            // DCHECK_EQ(src > pos, to_shift > count);
            // DCHECK_IMPLIES(src > pos, dst == end);
            while src > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                <Self as MovingOverwrite<A0>>::moving_overwrite(self, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            self.m().end = self.end.add(count);
        }
        self.data.add(index)
    }

    #[inline]
    pub unsafe fn erase_with_count(&self, first: Ptr<A0>, count: usize) -> Ptr<A0> {
        // DCHECK(data <= first && first <= end());
        // DCHECK_LE(count, end() - first);
        let position = first;
        self.moving_overwrite_with_src_end_2(position, position.add(count), self.end_mut());
        self.m().end = self.end.offset((count as isize).wrapping_neg());
        position
    }
}

impl ZoneVector<u8> {
    #[inline]
    pub unsafe fn with_size_u8(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<u8>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_u8(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, 0);
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    pub unsafe fn reserve_raw(p0: *mut Self, p1: usize) { (*p0).reserve(p1) }
}

impl ZoneVector<u32> {
    #[inline]
    pub unsafe fn with_size_u32(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<u32>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, 0);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn with_size_usize_usize(size: usize, zone: Ptr<Zone>) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<usize>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at(p, 0);
            p = p.add(1);
        }
        this
    }
}

impl<T: Copy> ZoneVector<ZoneVector<T>> {
    #[inline]
    pub unsafe fn with_size_and_def_usize(size: usize, def: Ptr<ZoneVector<T>>, zone: Ptr<Zone>) -> Self
    where
        ZoneVector<T>: Assign,
    {
        let mut this = Self {
            zone,
            data: if size > 0 { zone.allocate_array::<ZoneVector<T>>(size) } else { Ptr::null() },
            end: Ptr::null(),
            capacity: Ptr::null(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            this.emplace_at_2(p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_at_move(&self, target: Ptr<ZoneVector<T>>, other: Ptr<ZoneVector<T>>) {
        target.construct_move(other);
    }

    #[inline]
    pub unsafe fn emplace_at_2(&self, target: Ptr<ZoneVector<T>>, other: Ptr<ZoneVector<T>>)
    where
        ZoneVector<T>: Assign,
    {
        target.construct_copy(other);
    }
}

impl ZoneVector<OpenLoop> {
    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }

    #[inline]
    pub unsafe fn push_back_open_loop(&self, value: Ptr<OpenLoop>) { self.emplace_back_open_loop(value); }

    #[inline]
    pub unsafe fn pop_back_open_loop(&self) {
        // DCHECK_GT(end, data);
        self.m().end = self.end.sub(1);
        self.end.destroy();
    }

    #[inline]
    pub unsafe fn emplace_back_open_loop(&self, args: Ptr<OpenLoop>) -> Ptr<OpenLoop> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, OpenLoop::new_move(args));
        ptr
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_open_loop(&self, dst: Ptr<OpenLoop>, src: Ptr<OpenLoop>) {
        self.emplace_at(dst, OpenLoop::new_move(src));
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_open_loop(
        &self,
        mut dst: Ptr<OpenLoop>,
        mut src: Ptr<OpenLoop>,
        src_end: Ptr<OpenLoop>,
    ) {
        while src < src_end {
            self.move_to_new_storage_open_loop(dst, src);
            src.destroy();
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> {
    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }

    #[inline]
    pub unsafe fn resize_with_value_loop_info(
        &self,
        new_size: usize,
        value: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
    ) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at_loop_info(p, value);
            p = p.add(1);
        }
        let mut p = new_end;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_loop_info(
        &self,
        mut dst: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
        mut src: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
        src_end: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
    ) {
        while src < src_end {
            self.move_to_new_storage(dst, src);
            src.destroy();
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn emplace_at_loop_info(
        &self,
        target: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
        p1: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
    ) {
        target.construct_copy(p1);
    }

    #[inline]
    pub unsafe fn emplace_at_loop_info_move(
        &self,
        target: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
        p1: Ptr<TurboshaftSpecialRPONumbererLoopInfo>,
    ) {
        target.construct_move(p1);
    }
}

impl ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> {
    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }

    #[inline]
    pub unsafe fn pop_back_special_rpo_stack_frame(&self) {
        // DCHECK_GT(end, data);
        self.m().end = self.end.sub(1);
        self.end.destroy();
    }

    #[inline]
    pub unsafe fn emplace_back_block(
        &self,
        args: Ptr<Ptr<Block>>,
        args_2: Ptr<i32>,
        args_3: Ptr<SmallVector<Ptr<Block>, 4>>,
    ) -> Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        {
            let a = *args;
            let a_2 = *args_2 as usize;
            rt::object!(
                SmallVector<Ptr<Block>, 4>,
                t = <SmallVector<Ptr<Block>, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(args_3)
            );
            ptr.construct(a, a_2, t);
        }
        ptr
    }

    #[inline(always)]
    pub unsafe fn move_to_new_storage_with_src_end_special_rpo_stack_frame(
        &self,
        mut dst: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
        mut src: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
        src_end: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
    ) {
        while src < src_end {
            self.move_to_new_storage(dst, src);
            src.destroy();
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn emplace_at_special_rpo_stack_frame(
        &self,
        target: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
        p1: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>,
    ) {
        target.construct_move(p1);
    }
}

impl ZoneVector<MergeStatePtr> {
    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = self.data;
        while p < self.end {
            p.destroy();
            p = p.add(1);
        }
        if !self.data.is_null() {}
    }
}

impl ZoneVector<pair<Variable, OpIndex>> {
    #[inline]
    pub unsafe fn assign_other_variable(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let mut dst = self.data;
            while dst < self.end && src < other.end {
                let src_2 = src;
                dst.assign(src_2);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < other.end {
                self.emplace_at(dst, *src);
                dst = dst.add(1);
                src = src.add(1);
            }
            self.m().end = dst;
        } else {
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<pair<Variable, OpIndex>>(new_cap);
                self.copy_to_new_storage_src_variable(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_variable(
        &self,
        mut dst: Ptr<pair<Variable, OpIndex>>,
        mut src: Ptr<pair<Variable, OpIndex>>,
        src_end: Ptr<pair<Variable, OpIndex>>,
    ) {
        while src < src_end {
            self.copy_to_new_storage(dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector<ZoneVector<MapRef>> {
    #[inline]
    pub unsafe fn assign_other_map_ref(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let mut dst = self.data;
            while dst < self.end && src < other.end {
                let src_2 = src;
                dst.assign_other(src_2);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < other.end {
                self.emplace_at_2(dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            self.m().end = dst;
        } else {
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<ZoneVector<MapRef>>(new_cap);
                self.copy_to_new_storage_src_map_ref(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn push_back_map_ref(&self, value: Ptr<ZoneVector<MapRef>>) { self.emplace_back_map_ref(value); }

    #[inline]
    pub unsafe fn emplace_back_map_ref(&self, args: Ptr<ZoneVector<MapRef>>) -> Ptr<ZoneVector<MapRef>> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        ptr.construct_move(args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_map_ref(&self, dst: Ptr<ZoneVector<MapRef>>, src: Ptr<ZoneVector<MapRef>>) {
        self.emplace_at_2(dst, src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_map_ref(
        &self,
        mut dst: Ptr<ZoneVector<MapRef>>,
        mut src: Ptr<ZoneVector<MapRef>>,
        src_end: Ptr<ZoneVector<MapRef>>,
    ) {
        while src < src_end {
            self.copy_to_new_storage_map_ref(dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector<PropertyAccessInfo> {
    #[inline]
    pub unsafe fn assign_other_property_access_info(&self, other: Ptr<Self>) -> Ptr<Self> {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = other.data;
        if self.capacity() >= other.size() && self.zone == other.zone {
            let mut dst = self.data;
            while dst < self.end && src < other.end {
                let src_2 = src;
                dst.assign(src_2);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < other.end {
                self.emplace_at_property_access_info(dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            self.m().end = dst;
        } else {
            if !self.data.is_null() {}
            let new_cap = other.capacity();
            if new_cap > 0 {
                self.m().data = self.zone.allocate_array::<PropertyAccessInfo>(new_cap);
                self.copy_to_new_storage_src_property_access_info(self.data, other.data, other.end);
            } else {
                self.m().data = Ptr::null();
            }
            self.m().capacity = self.data.add(new_cap);
            self.m().end = self.data.add(other.size());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn push_back_copy_property_access_info(&self, value: Ptr<PropertyAccessInfo>) {
        self.ensure_one_more_capacity();
        self.emplace_at_property_access_info(
            {
                let v = self.end;
                self.m().end = v.add(1);
                v
            },
            value,
        );
    }

    #[inline]
    pub unsafe fn push_back_property_access_info(&self, value: Ptr<PropertyAccessInfo>) {
        self.emplace_back_property_access_info(value);
    }

    #[inline]
    pub unsafe fn emplace_back_property_access_info(&self, args: Ptr<PropertyAccessInfo>) -> Ptr<PropertyAccessInfo> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        ptr.construct_move(args);
        ptr
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_property_access_info(
        &self,
        dst: Ptr<PropertyAccessInfo>,
        src: Ptr<PropertyAccessInfo>,
    ) {
        self.emplace_at_property_access_info(dst, src);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_property_access_info(
        &self,
        mut dst: Ptr<PropertyAccessInfo>,
        mut src: Ptr<PropertyAccessInfo>,
        src_end: Ptr<PropertyAccessInfo>,
    ) {
        while src < src_end {
            self.copy_to_new_storage_property_access_info(dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }

    #[inline]
    pub unsafe fn emplace_at_property_access_info(&self, target: Ptr<PropertyAccessInfo>, p1: Ptr<PropertyAccessInfo>) {
        target.construct_copy(p1);
    }

    #[inline]
    pub unsafe fn emplace_at_property_access_info_move(
        &self,
        target: Ptr<PropertyAccessInfo>,
        p1: Ptr<PropertyAccessInfo>,
    ) {
        target.construct_move(p1);
    }
}

impl ZoneVector<LoopInfo> {
    #[inline]
    pub unsafe fn release(&self) -> Vector<LoopInfo> {
        let ret_ = vector_of(self.p());
        self.m().capacity = Ptr::null();
        self.m().end = Ptr::null();
        self.m().data = self.end;
        ret_
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref(
        &self,
        args: Ptr<i32>,
        args_2: Ptr<i32>,
        args_3: Ptr<i32>,
        args_4: Ptr<i32>,
        args_5: Ptr<u16>,
        args_6: Ptr<i32>,
        args_7: Ptr<Ptr<Zone>>,
    ) -> Ptr<LoopInfo> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        ptr.construct_with_register_count(*args, *args_2, *args_3, *args_4, *args_5 as i32, *args_6, *args_7);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_at_loop_info_move(&self, target: Ptr<LoopInfo>, p1: Ptr<LoopInfo>) {
        target.construct_move(p1);
    }
}

impl ZoneVector<pair<Ptr<Phi>, Key>> {
    #[inline]
    pub unsafe fn swap(&self, other: Ptr<Self>) {
        // DCHECK_EQ(zone, other.zone);
        swap_mut(self.data.p(), other.data.p());
        swap_mut(self.end.p(), other.end.p());
        swap_mut(self.capacity.p(), other.capacity.p());
    }
}

impl ZoneVector<SourcePosition> {
    #[inline]
    pub unsafe fn resize_source_position(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(p, SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED));
            p = p.add(1);
        }
        self.m().end = new_end;
    }
}

impl ZoneVector<PushParameter> {
    #[inline]
    pub unsafe fn resize_push_parameter(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at(
                p,
                PushParameter::new(OpIndex::new(), LinkageLocation::for_any_register(MachineType::None_())),
            );
            p = p.add(1);
        }
        self.m().end = new_end;
    }
}

impl ZoneVector<Type> {
    #[inline]
    pub unsafe fn resize_type(&self, new_size: usize) {
        self.ensure_capacity(new_size);
        let new_end = self.data.add(new_size);
        let mut p = self.end;
        while p < new_end {
            self.emplace_at_type(p);
            p = p.add(1);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn emplace_at_type(&self, target: Ptr<Type>) { target.construct(); }
}

impl ZoneVector<ElementAccessInfo> {
    #[inline]
    pub unsafe fn push_back_copy_element_access_info(&self, value: Ptr<ElementAccessInfo>) {
        self.ensure_one_more_capacity();
        self.emplace_at_element_access_info(
            {
                let v = self.end;
                self.m().end = v.add(1);
                v
            },
            value,
        );
    }

    #[inline]
    pub unsafe fn emplace_at_element_access_info(&self, target: Ptr<ElementAccessInfo>, p1: Ptr<ElementAccessInfo>) {
        target.construct_copy(p1);
    }

    #[inline]
    pub unsafe fn emplace_at_element_access_info_move(
        &self,
        target: Ptr<ElementAccessInfo>,
        p1: Ptr<ElementAccessInfo>,
    ) {
        target.construct_move(p1);
    }
}

impl ZoneVector<LoopTreeLoop> {
    #[inline]
    pub unsafe fn push_back_loop_tree_loop(&self, value: Ptr<LoopTreeLoop>) { self.emplace_back_loop_tree_loop(value); }

    #[inline]
    pub unsafe fn emplace_back_loop_tree_loop(&self, args: Ptr<LoopTreeLoop>) -> Ptr<LoopTreeLoop> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        ptr.construct_move(args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_at_loop_tree_loop(&self, target: Ptr<LoopTreeLoop>, p1: Ptr<LoopTreeLoop>) {
        target.construct_move(p1);
    }
}

impl ZoneVector<WasmModuleBuilderWasmDataSegment> {
    #[inline]
    pub unsafe fn push_back_wasm_data_segment(&self, value: Ptr<WasmModuleBuilderWasmDataSegment>) {
        self.emplace_back_wasm_data_segment(value);
    }

    #[inline]
    pub unsafe fn emplace_back_wasm_data_segment(
        &self,
        args: Ptr<WasmModuleBuilderWasmDataSegment>,
    ) -> Ptr<WasmModuleBuilderWasmDataSegment> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        ptr.construct_move(args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_at_wasm_data_segment(
        &self,
        target: Ptr<WasmModuleBuilderWasmDataSegment>,
        p1: Ptr<WasmModuleBuilderWasmDataSegment>,
    ) {
        target.construct_move(p1);
    }
}

impl ZoneVector<WasmModuleBuilderWasmElemSegment> {
    #[inline]
    pub unsafe fn push_back_wasm_elem_segment(&self, value: Ptr<WasmModuleBuilderWasmElemSegment>) {
        self.emplace_back_wasm_elem_segment(value);
    }

    #[inline]
    pub unsafe fn emplace_back_wasm_elem_segment(
        &self,
        args: Ptr<WasmModuleBuilderWasmElemSegment>,
    ) -> Ptr<WasmModuleBuilderWasmElemSegment> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        ptr.construct_move(args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_at_wasm_elem_segment(
        &self,
        target: Ptr<WasmModuleBuilderWasmElemSegment>,
        p1: Ptr<WasmModuleBuilderWasmElemSegment>,
    ) {
        target.construct_move(p1);
    }
}

impl<T: Copy, U: Copy> ZoneVector<pair<T, U>> {
    #[inline]
    pub unsafe fn emplace_back_3<Args0: Copy, Args1: Copy, V: Copy, W: Copy>(
        &self,
        args: Ptr<V>,
        args_2: Ptr<W>,
    ) -> Ptr<pair<T, U>>
    where
        pair<T, U>: iterator::New<V, W, Args0, Args1>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, <pair<T, U> as iterator::New<V, W, Args0, Args1>>::new(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ConditionalChainEntry> {
    #[inline]
    pub unsafe fn emplace_back_i32_ref(
        &self,
        args: Ptr<Ptr<Expression>>,
        args_2: Ptr<Ptr<Expression>>,
        args_3: Ptr<i32>,
    ) -> Ptr<ConditionalChainEntry> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, ConditionalChainEntry::new(*args, *args_2, *args_3));
        ptr
    }
}

impl ZoneVector<FrameTranslationBuilderInstruction> {
    #[inline]
    pub unsafe fn emplace_back_signed_operand_signed_operand(
        &self,
        args: Ptr<TranslationOpcode>,
        args_2: Ptr<SignedOperand>,
        args_3: Ptr<SignedOperand>,
        args_4: Ptr<SignedOperand>,
        args_5: Ptr<UnsignedOperand>,
        args_6: Ptr<SignedOperand>,
        args_7: Ptr<SignedOperand>,
    ) -> Ptr<FrameTranslationBuilderInstruction> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilderInstruction::new_signed_operand_signed_operand(
                *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7,
            ),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_signed_operand_ref<T: Copy, U: Copy>(
        &self,
        args: Ptr<TranslationOpcode>,
        args_2: Ptr<SignedOperand>,
        args_3: Ptr<SignedOperand>,
        args_4: Ptr<T>,
        args_5: Ptr<U>,
    ) -> Ptr<FrameTranslationBuilderInstruction>
    where
        FrameTranslationBuilderInstruction: NewWith3Operands<T, U>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(
            ptr,
            <FrameTranslationBuilderInstruction as NewWith3Operands<T, U>>::new(
                *args, *args_2, *args_3, *args_4, *args_5,
            ),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref_signed_operand<T: Copy>(
        &self,
        args: Ptr<TranslationOpcode>,
        args_2: Ptr<SignedOperand>,
        args_3: Ptr<T>,
        args_4: Ptr<UnsignedOperand>,
    ) -> Ptr<FrameTranslationBuilderInstruction>
    where
        FrameTranslationBuilderInstruction: NewWith2Operands<T>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(
            ptr,
            <FrameTranslationBuilderInstruction as NewWith2Operands<T>>::new(*args, *args_2, *args_3, *args_4),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref_ref<T: Copy, U: Copy>(
        &self,
        args: Ptr<TranslationOpcode>,
        args_2: Ptr<T>,
        args_3: Ptr<U>,
    ) -> Ptr<FrameTranslationBuilderInstruction>
    where
        FrameTranslationBuilderInstruction: NewWithOperands<T, U>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, <FrameTranslationBuilderInstruction as NewWithOperands<T, U>>::new(*args, *args_2, *args_3));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_translation_opcode<T: Copy>(
        &self,
        args: Ptr<TranslationOpcode>,
        args_2: Ptr<T>,
    ) -> Ptr<FrameTranslationBuilderInstruction>
    where
        FrameTranslationBuilderInstruction: New<T>,
    {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, <FrameTranslationBuilderInstruction as New<T>>::new(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ZoneVector<bool>> {
    #[inline]
    pub unsafe fn emplace_back_bool(&self, args: Ptr<i32>, args_2: Ptr<Ptr<Zone>>) -> Ptr<ZoneVector<bool>> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<bool>::with_size_bool(*args as usize, *args_2));
        ptr
    }
}

impl ZoneVector<EffectHandlerInfo> {
    #[inline]
    pub unsafe fn emplace_back_i32(
        &self,
        args: Ptr<EffectHandlerTagIndex>,
        args_2: Ptr<Ptr<rt::c_void>>,
        args_3: Ptr<i32>,
        args_4: Ptr<CanonicalTypeIndex>,
    ) -> Ptr<EffectHandlerInfo> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, EffectHandlerInfo::new(*args, Ptr::null(), *args_3, *args_4));
        ptr
    }
}

impl ZoneVector<MultiUserBits> {
    #[inline]
    pub unsafe fn emplace_back_i32(
        &self,
        args: Ptr<Ptr<Operation>>,
        args_2: Ptr<DemandState>,
        args_3: Ptr<i32>,
    ) -> Ptr<MultiUserBits> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, MultiUserBits::new(*args, *args_2, *args_3 as u32));
        ptr
    }
}

impl ZoneVector<BlockPatch> {
    #[inline]
    pub unsafe fn emplace_back_block_patch(
        &self,
        args: Ptr<isize>,
        args_2: Ptr<Ptr<maglev_ir::Node>>,
    ) -> Ptr<BlockPatch> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(BlockPatch);
            v.diff = *args;
            v.new_node = *args_2;
            v
        });
        ptr
    }
}

impl ZoneVector<WasmCodeRange> {
    #[inline]
    pub unsafe fn emplace_back_wasm_code_range(&self, args: Ptr<u32>, args_2: Ptr<u32>) -> Ptr<WasmCodeRange> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, WasmCodeRange::with_start(*args as i32, *args_2 as i32));
        ptr
    }
}

impl ZoneVector<WasmModuleBuilderRecGroup> {
    #[inline]
    pub unsafe fn emplace_back_rec_group_u32(
        &self,
        args: Ptr<u32>,
        args_2: Ptr<u32>,
    ) -> Ptr<WasmModuleBuilderRecGroup> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(WasmModuleBuilderRecGroup);
            v.start_index = *args;
            v.size = *args_2;
            v
        });
        ptr
    }
}

impl ZoneVector<WasmElemSegmentEntry> {
    #[inline]
    pub unsafe fn emplace_back_wasm_elem_segment_entry(
        &self,
        args: Ptr<WasmElemSegmentEntryKind>,
        args_2: Ptr<i32>,
    ) -> Ptr<WasmElemSegmentEntry> {
        self.ensure_one_more_capacity();
        let ptr = self.end;
        self.m().end = ptr.add(1);
        rt::new_at(ptr, WasmElemSegmentEntry::new(*args, *args_2 as u32));
        ptr
    }
}

impl NodeVector {
    #[inline]
    pub unsafe fn insert_const_iterator(
        &self,
        pos: Ptr<Ptr<Node>>,
        first: UsesConstIterator,
        last: UsesConstIterator,
    ) -> Ptr<Ptr<Node>> {
        let position: Ptr<Ptr<Node>>;
        if pos == self.end_mut() {
            position = self.end;
            while first.ne(last) {
                self.ensure_one_more_capacity();
                self.emplace_at(
                    {
                        let v = self.end;
                        self.m().end = v.add(1);
                        v
                    },
                    first.post_inc(0).deref(),
                );
            }
        } else {
            unimplemented!();
        }
        position
    }
}

pub const MIN_CAPACITY: usize = 2;

impl ZoneVector<pair<i32, i32>> {
    #[inline(always)]
    pub unsafe fn copying_overwrite_i32(&self, dst: Ptr<pair<i32, i32>>, src: Ptr<pair<i32, i32>>) { dst.assign(src); }
}

impl ZoneVector<InactiveLiveRange> {
    #[inline(always)]
    pub unsafe fn copying_overwrite_inactive_live_range(
        &self,
        dst: Ptr<InactiveLiveRange>,
        src: Ptr<InactiveLiveRange>,
    ) {
        dst.assign(src);
    }
}

impl rt::Destroy for ZoneVector<OpenLoop> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<OpenLoop>) { ZoneVector::<OpenLoop>::destroy(&*this) }
}

impl rt::Destroy for ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>) {
        ZoneVector::<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>::destroy(&*this)
    }
}

impl<T: Copy> NewWithZone<Ptr<Zone>, false, (), (), (), false> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn new(zone: Ptr<Zone>) -> Self { ZoneVector::<T>::new(zone) }
}

impl<T: Copy> NewWithObject<initializer_list<T>, Ptr<Zone>> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn new(list: initializer_list<T>, zone: Ptr<Zone>) -> Self { ZoneVector::<T>::with_list(list, zone) }
}

pub trait Assign: Sized {
    unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as Destroy_4: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as Destroy_4: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as Destroy_4: destroy(&self) = Self::destroy);

impl<T: Copy> Assign for ZoneVector<Ptr<T>> {
    #[inline(always)]
    unsafe fn assign(&self, other: Ptr<ZoneVector<Ptr<T>>>) -> Ptr<ZoneVector<Ptr<T>>> {
        ZoneVector::<Ptr<T>>::assign_other(self, other)
    }
}

rt::forward!(ZoneVector<u8> as Assign: assign(&self, other: Ptr<ZoneVector<u8>>) -> Ptr<ZoneVector<u8>> = Self::assign_other);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as Assign: assign(&self, other: Ptr<ZoneVector<Trivial>>) -> Ptr<ZoneVector<Trivial>> = Self::assign_other);
rt::forward!(ZoneVector<InactiveLiveRange> as Assign: assign(&self, other: Ptr<ZoneVector<InactiveLiveRange>>) -> Ptr<ZoneVector<InactiveLiveRange>> = Self::assign_other);
rt::forward!(ZoneVector<MapRef> as Assign: assign(&self, other: Ptr<ZoneVector<MapRef>>) -> Ptr<ZoneVector<MapRef>> = Self::assign_other);
rt::forward!(ZoneVector<OptionalObjectRef> as Assign: assign(&self, other: Ptr<ZoneVector<OptionalObjectRef>>) -> Ptr<ZoneVector<OptionalObjectRef>> = Self::assign_other);
rt::forward!(ZoneVector<ElidedStringPart> as Assign: assign(&self, other: Ptr<ZoneVector<ElidedStringPart>>) -> Ptr<ZoneVector<ElidedStringPart>> = Self::assign_other);
rt::forward!(ZoneVector<pair<Variable, OpIndex>> as Assign: assign(&self, other: Ptr<ZoneVector<pair<Variable, OpIndex>>>) -> Ptr<ZoneVector<pair<Variable, OpIndex>>> = Self::assign_other_variable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as Assign: assign(&self, other: Ptr<ZoneVector<CopyAssignable>>) -> Ptr<ZoneVector<CopyAssignable>> = Self::assign_other_copy_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as Assign: assign(&self, other: Ptr<ZoneVector<MoveAssignable>>) -> Ptr<ZoneVector<MoveAssignable>> = Self::assign_other_move_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as Assign: assign(&self, other: Ptr<ZoneVector<NotAssignable>>) -> Ptr<ZoneVector<NotAssignable>> = Self::assign_other_not_assignable);
rt::forward!(ZoneVector<ZoneVector<MapRef>> as Assign: assign(&self, other: Ptr<ZoneVector<ZoneVector<MapRef>>>) -> Ptr<ZoneVector<ZoneVector<MapRef>>> = Self::assign_other_map_ref);
rt::forward!(ZoneVector<PropertyAccessInfo> as Assign: assign(&self, other: Ptr<ZoneVector<PropertyAccessInfo>>) -> Ptr<ZoneVector<PropertyAccessInfo>> = Self::assign_other_property_access_info);

impl<T: Copy> Resize for ZoneVector<Ptr<T>> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { ZoneVector::<Ptr<T>>::resize_usize(self, new_size) }
}

rt::forward!(IntVector as Resize: resize(&self, new_size: usize) = Self::resize_i32);

impl<T: Copy> Resize for ZoneVector<optional_3<T>> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { ZoneVector::<optional_3<T>>::resize(self, new_size) }
}

rt::forward!(ZoneVector<Handle<Object>> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(InstructionOperandVector as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<RepresentationSelectorNodeInfo> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<RpoNumber> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<PerNodeData> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<BlockIndex> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<MaybeRegisterRepresentation> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<OpIndex> as Resize: resize(&self, new_size: usize) = Self::resize);

impl Resize for ZoneVector<MaybeSnapshot<Ptr<ValueNode>>> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { ZoneVector::<MaybeSnapshot<Ptr<ValueNode>>>::resize(self, new_size) }
}

rt::forward!(ZoneVector<V<Any>> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<BytecodeLabel> as Resize: resize(&self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<SourcePosition> as Resize: resize(&self, new_size: usize) = Self::resize_source_position);
rt::forward!(ZoneVector<Type> as Resize: resize(&self, new_size: usize) = Self::resize_type);

pub trait CopyingOverwrite<A0>: Sized {
    unsafe fn copying_overwrite(&self, dst: Ptr<A0>, src: Ptr<A0>);
}

pub trait NewWithKind<T, U>: Sized {
    unsafe fn new(kind: T, index: U) -> Self;
}

pub trait NewWithSig<T, U, V, W>: Sized {
    unsafe fn new(sig: T, supertype: U, is_final: V, is_shared: W) -> Self;
}

pub trait NewWith3Operands<T2, T3>: Sized {
    unsafe fn new(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: T2,
        operands_4: T3,
    ) -> FrameTranslationBuilderInstruction;
}

pub trait NewWith2Operands<T1>: Sized {
    unsafe fn new(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: T1,
        operands_3: UnsignedOperand,
    ) -> FrameTranslationBuilderInstruction;
}

pub trait NewWithOperands<T0, T1>: Sized {
    unsafe fn new(opcode: TranslationOpcode, operands: T0, operands_2: T1) -> FrameTranslationBuilderInstruction;
}

pub trait New<T0>: Sized {
    unsafe fn new(opcode: TranslationOpcode, operands: T0) -> FrameTranslationBuilderInstruction;
}

pub trait Erase<A0>: Sized {
    unsafe fn erase(&self, first: Ptr<A0>, count: usize) -> Ptr<A0>;
}

pub trait EmplaceAt<T>: Sized {
    unsafe fn emplace_at(&self, target: Ptr<T>, other: Ptr<T>);
}

impl<T: Copy, U: Copy> MoveToNewStorage<pair<T, U>> for ZoneVector<pair<T, U>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(&self, dst: Ptr<pair<T, U>>, src: Ptr<pair<T, U>>) {
        ZoneVector::<pair<T, U>>::move_to_new_storage_ptr(self, dst, src)
    }
}

rt::forward!(DeoptimizationVector as MoveToNewStorage<DeoptimizationEntry>: move_to_new_storage(&self, dst: Ptr<DeoptimizationEntry>, src: Ptr<DeoptimizationEntry>) = Self::move_to_new_storage_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as MoveToNewStorage<CopyAssignable>: move_to_new_storage(&self, dst: Ptr<CopyAssignable>, src: Ptr<CopyAssignable>) = Self::move_to_new_storage_copy_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as MoveToNewStorage<MoveAssignable>: move_to_new_storage(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>) = Self::move_to_new_storage);

impl<T: Copy> MoveToNewStorage<ZoneVector<T>> for ZoneVector<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(&self, dst: Ptr<ZoneVector<T>>, src: Ptr<ZoneVector<T>>) {
        ZoneVector::<ZoneVector<T>>::move_to_new_storage(self, dst, src)
    }
}

rt::forward!(ZoneVector<ElementAccessInfo> as MoveToNewStorage<ElementAccessInfo>: move_to_new_storage(&self, dst: Ptr<ElementAccessInfo>, src: Ptr<ElementAccessInfo>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<LoopInfo> as MoveToNewStorage<LoopInfo>: move_to_new_storage(&self, dst: Ptr<LoopInfo>, src: Ptr<LoopInfo>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<LoopTreeLoop> as MoveToNewStorage<LoopTreeLoop>: move_to_new_storage(&self, dst: Ptr<LoopTreeLoop>, src: Ptr<LoopTreeLoop>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<PropertyAccessInfo> as MoveToNewStorage<PropertyAccessInfo>: move_to_new_storage(&self, dst: Ptr<PropertyAccessInfo>, src: Ptr<PropertyAccessInfo>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> as MoveToNewStorage<TurboshaftSpecialRPONumbererLoopInfo>: move_to_new_storage(&self, dst: Ptr<TurboshaftSpecialRPONumbererLoopInfo>, src: Ptr<TurboshaftSpecialRPONumbererLoopInfo>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> as MoveToNewStorage<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>: move_to_new_storage(&self, dst: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>, src: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<WasmModuleBuilderWasmDataSegment> as MoveToNewStorage<WasmModuleBuilderWasmDataSegment>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmDataSegment>, src: Ptr<WasmModuleBuilderWasmDataSegment>) = Self::move_to_new_storage);
rt::forward!(ZoneVector<WasmModuleBuilderWasmElemSegment> as MoveToNewStorage<WasmModuleBuilderWasmElemSegment>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmElemSegment>, src: Ptr<WasmModuleBuilderWasmElemSegment>) = Self::move_to_new_storage);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as MoveToNewStorage<NotAssignable>: move_to_new_storage(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>) = Self::move_to_new_storage_not_assignable);
rt::forward!(ZoneVector<bool> as CopyingOverwrite<bool>: copying_overwrite(&self, dst: Ptr<bool>, src: Ptr<bool>) = Self::copying_overwrite);
rt::forward!(IntVector as CopyingOverwrite<i32>: copying_overwrite(&self, dst: Ptr<i32>, src: Ptr<i32>) = Self::copying_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as CopyingOverwrite<CopyAssignable>: copying_overwrite(&self, dst: Ptr<CopyAssignable>, src: Ptr<CopyAssignable>) = Self::copying_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as CopyingOverwrite<Trivial>: copying_overwrite(&self, dst: Ptr<Trivial>, src: Ptr<Trivial>) = Self::copying_overwrite);

impl<T: Copy> CopyingOverwrite<Ptr<T>> for ZoneVector<Ptr<T>> {
    #[inline(always)]
    unsafe fn copying_overwrite(&self, dst: Ptr<Ptr<T>>, src: Ptr<Ptr<T>>) {
        ZoneVector::<Ptr<T>>::copying_overwrite(self, dst, src)
    }
}

rt::forward!(ZoneVector<RpoNumber> as CopyingOverwrite<RpoNumber>: copying_overwrite(&self, dst: Ptr<RpoNumber>, src: Ptr<RpoNumber>) = Self::copying_overwrite);
rt::forward!(ZoneVector<StateValueDescriptor> as CopyingOverwrite<StateValueDescriptor>: copying_overwrite(&self, dst: Ptr<StateValueDescriptor>, src: Ptr<StateValueDescriptor>) = Self::copying_overwrite);
rt::forward!(ZoneVector<TurbolizerInstructionStartInfo> as CopyingOverwrite<TurbolizerInstructionStartInfo>: copying_overwrite(&self, dst: Ptr<TurbolizerInstructionStartInfo>, src: Ptr<TurbolizerInstructionStartInfo>) = Self::copying_overwrite);
rt::forward!(ZoneVector<UseInterval> as CopyingOverwrite<UseInterval>: copying_overwrite(&self, dst: Ptr<UseInterval>, src: Ptr<UseInterval>) = Self::copying_overwrite);
rt::forward!(ZoneVector<MapMaskAndOr> as CopyingOverwrite<MapMaskAndOr>: copying_overwrite(&self, dst: Ptr<MapMaskAndOr>, src: Ptr<MapMaskAndOr>) = Self::copying_overwrite);
rt::forward!(ZoneVector<OpIndex> as CopyingOverwrite<OpIndex>: copying_overwrite(&self, dst: Ptr<OpIndex>, src: Ptr<OpIndex>) = Self::copying_overwrite);
rt::forward!(ZoneVector<StoreObservability> as CopyingOverwrite<StoreObservability>: copying_overwrite(&self, dst: Ptr<StoreObservability>, src: Ptr<StoreObservability>) = Self::copying_overwrite);
rt::forward!(ZoneVector<Type> as CopyingOverwrite<Type>: copying_overwrite(&self, dst: Ptr<Type>, src: Ptr<Type>) = Self::copying_overwrite);
rt::forward!(ZoneVector<ValueType> as CopyingOverwrite<ValueType>: copying_overwrite(&self, dst: Ptr<ValueType>, src: Ptr<ValueType>) = Self::copying_overwrite);
rt::forward!(ZoneVector<pair<i32, i32>> as CopyingOverwrite<pair<i32, i32>>: copying_overwrite(&self, dst: Ptr<pair<i32, i32>>, src: Ptr<pair<i32, i32>>) = Self::copying_overwrite_i32);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as CopyingOverwrite<MoveAssignable>: copying_overwrite(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>) = Self::copying_overwrite_move_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as CopyingOverwrite<NotAssignable>: copying_overwrite(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>) = Self::copying_overwrite_not_assignable);
rt::forward!(ZoneVector<InactiveLiveRange> as CopyingOverwrite<InactiveLiveRange>: copying_overwrite(&self, dst: Ptr<InactiveLiveRange>, src: Ptr<InactiveLiveRange>) = Self::copying_overwrite_inactive_live_range);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as MovingOverwrite<CopyAssignable>: moving_overwrite(&self, dst: Ptr<CopyAssignable>, src: Ptr<CopyAssignable>) = Self::moving_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as MovingOverwrite<NotAssignable>: moving_overwrite(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>) = Self::moving_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as MovingOverwrite<MoveAssignable>: moving_overwrite(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>) = Self::moving_overwrite_move_assignable);

pub trait MoveToNewStorage<T>: Sized {
    unsafe fn move_to_new_storage(&self, dst: Ptr<T>, src: Ptr<T>);
}

rt::forward!(ZoneVector<OpenLoop> as MoveToNewStoragePhiRewire<OpenLoop>: move_to_new_storage(&self, dst: Ptr<OpenLoop>, src: Ptr<OpenLoop>, src_end: Ptr<OpenLoop>) = Self::move_to_new_storage_with_src_end_open_loop);
rt::forward!(ZoneVector<PhiRewire> as MoveToNewStoragePhiRewire<PhiRewire>: move_to_new_storage(&self, dst: Ptr<PhiRewire>, src: Ptr<PhiRewire>, src_end: Ptr<PhiRewire>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<TransitionElementsKindInfo> as MoveToNewStoragePhiRewire<TransitionElementsKindInfo>: move_to_new_storage(&self, dst: Ptr<TransitionElementsKindInfo>, src: Ptr<TransitionElementsKindInfo>, src_end: Ptr<TransitionElementsKindInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<bool> as MoveToNewStoragePhiRewire<bool>: move_to_new_storage(&self, dst: Ptr<bool>, src: Ptr<bool>, src_end: Ptr<bool>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<i8> as MoveToNewStoragePhiRewire<i8>: move_to_new_storage(&self, dst: Ptr<i8>, src: Ptr<i8>, src_end: Ptr<i8>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy> MoveToNewStoragePhiRewire<Ptr<T>> for ZoneVector<Ptr<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(&self, dst: Ptr<Ptr<T>>, src: Ptr<Ptr<T>>, src_end: Ptr<Ptr<T>>) {
        ZoneVector::<Ptr<T>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

rt::forward!(IntVector as MoveToNewStoragePhiRewire<i32>: move_to_new_storage(&self, dst: Ptr<i32>, src: Ptr<i32>, src_end: Ptr<i32>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<array<Ptr<Node>, 8>> as MoveToNewStoragePhiRewire<array<Ptr<Node>, 8>>: move_to_new_storage(&self, dst: Ptr<array<Ptr<Node>, 8>>, src: Ptr<array<Ptr<Node>, 8>>, src_end: Ptr<array<Ptr<Node>, 8>>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy> MoveToNewStoragePhiRewire<optional_3<T>> for ZoneVector<optional_3<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<optional_3<T>>,
        src: Ptr<optional_3<T>>,
        src_end: Ptr<optional_3<T>>,
    ) {
        ZoneVector::<optional_3<T>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

rt::forward!(ZoneVector<u8> as MoveToNewStoragePhiRewire<u8>: move_to_new_storage(&self, dst: Ptr<u8>, src: Ptr<u8>, src_end: Ptr<u8>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<u32> as MoveToNewStoragePhiRewire<u32>: move_to_new_storage(&self, dst: Ptr<u32>, src: Ptr<u32>, src_end: Ptr<u32>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<usize> as MoveToNewStoragePhiRewire<usize>: move_to_new_storage(&self, dst: Ptr<usize>, src: Ptr<usize>, src_end: Ptr<usize>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<u16> as MoveToNewStoragePhiRewire<u16>: move_to_new_storage(&self, dst: Ptr<u16>, src: Ptr<u16>, src_end: Ptr<u16>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ConditionalChainEntry> as MoveToNewStoragePhiRewire<ConditionalChainEntry>: move_to_new_storage(&self, dst: Ptr<ConditionalChainEntry>, src: Ptr<ConditionalChainEntry>, src_end: Ptr<ConditionalChainEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<FeedbackSlotKind> as MoveToNewStoragePhiRewire<FeedbackSlotKind>: move_to_new_storage(&self, dst: Ptr<FeedbackSlotKind>, src: Ptr<FeedbackSlotKind>, src_end: Ptr<FeedbackSlotKind>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<FrameTranslationBuilderInstruction> as MoveToNewStoragePhiRewire<FrameTranslationBuilderInstruction>: move_to_new_storage(&self, dst: Ptr<FrameTranslationBuilderInstruction>, src: Ptr<FrameTranslationBuilderInstruction>, src_end: Ptr<FrameTranslationBuilderInstruction>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy> MoveToNewStoragePhiRewire<Handle_2<T>> for ZoneVector<Handle_2<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(&self, dst: Ptr<Handle_2<T>>, src: Ptr<Handle_2<T>>, src_end: Ptr<Handle_2<T>>) {
        ZoneVector::<Handle_2<T>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

rt::forward!(ZoneVector<Handle<Object>> as MoveToNewStoragePhiRewire<Handle<Object>>: move_to_new_storage(&self, dst: Ptr<Handle<Object>>, src: Ptr<Handle<Object>>, src_end: Ptr<Handle<Object>>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<MachineRepresentation> as MoveToNewStoragePhiRewire<MachineRepresentation>: move_to_new_storage(&self, dst: Ptr<MachineRepresentation>, src: Ptr<MachineRepresentation>, src_end: Ptr<MachineRepresentation>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<MaglevSafepointTableBuilderEntryBuilder> as MoveToNewStoragePhiRewire<MaglevSafepointTableBuilderEntryBuilder>: move_to_new_storage(&self, dst: Ptr<MaglevSafepointTableBuilderEntryBuilder>, src: Ptr<MaglevSafepointTableBuilderEntryBuilder>, src_end: Ptr<MaglevSafepointTableBuilderEntryBuilder>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<NaryOperationEntry> as MoveToNewStoragePhiRewire<NaryOperationEntry>: move_to_new_storage(&self, dst: Ptr<NaryOperationEntry>, src: Ptr<NaryOperationEntry>, src_end: Ptr<NaryOperationEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<InlinedFunctionHolder> as MoveToNewStoragePhiRewire<InlinedFunctionHolder>: move_to_new_storage(&self, dst: Ptr<InlinedFunctionHolder>, src: Ptr<InlinedFunctionHolder>, src_end: Ptr<InlinedFunctionHolder>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SourcePosition> as MoveToNewStoragePhiRewire<SourcePosition>: move_to_new_storage(&self, dst: Ptr<SourcePosition>, src: Ptr<SourcePosition>, src_end: Ptr<SourcePosition>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SourceRange> as MoveToNewStoragePhiRewire<SourceRange>: move_to_new_storage(&self, dst: Ptr<SourceRange>, src: Ptr<SourceRange>, src_end: Ptr<SourceRange>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<Tagged<SourceTextModule>> as MoveToNewStoragePhiRewire<Tagged<SourceTextModule>>: move_to_new_storage(&self, dst: Ptr<Tagged<SourceTextModule>>, src: Ptr<Tagged<SourceTextModule>>, src_end: Ptr<Tagged<SourceTextModule>>) = Self::move_to_new_storage_with_src_end);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as MoveToNewStoragePhiRewire<Trivial>: move_to_new_storage(&self, dst: Ptr<Trivial>, src: Ptr<Trivial>, src_end: Ptr<Trivial>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmInliningPosition> as MoveToNewStoragePhiRewire<WasmInliningPosition>: move_to_new_storage(&self, dst: Ptr<WasmInliningPosition>, src: Ptr<WasmInliningPosition>, src_end: Ptr<WasmInliningPosition>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<GapJumpRecordRecord> as MoveToNewStoragePhiRewire<GapJumpRecordRecord>: move_to_new_storage(&self, dst: Ptr<GapJumpRecordRecord>, src: Ptr<GapJumpRecordRecord>, src_end: Ptr<GapJumpRecordRecord>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<EffectHandlerInfo> as MoveToNewStoragePhiRewire<EffectHandlerInfo>: move_to_new_storage(&self, dst: Ptr<EffectHandlerInfo>, src: Ptr<EffectHandlerInfo>, src_end: Ptr<EffectHandlerInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<CodeGeneratorHandlerInfo> as MoveToNewStoragePhiRewire<CodeGeneratorHandlerInfo>: move_to_new_storage(&self, dst: Ptr<CodeGeneratorHandlerInfo>, src: Ptr<CodeGeneratorHandlerInfo>, src_end: Ptr<CodeGeneratorHandlerInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<Constant> as MoveToNewStoragePhiRewire<Constant>: move_to_new_storage(&self, dst: Ptr<Constant>, src: Ptr<Constant>, src_end: Ptr<Constant>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy, const N: u32> MoveToNewStoragePhiRewire<ControlPathState<T, N>> for ZoneVector<ControlPathState<T, N>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<ControlPathState<T, N>>,
        src: Ptr<ControlPathState<T, N>>,
        src_end: Ptr<ControlPathState<T, N>>,
    ) {
        ZoneVector::<ControlPathState<T, N>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

rt::forward!(ZoneVector<FunctionalList<LoopVariableOptimizerConstraint>> as MoveToNewStoragePhiRewire<FunctionalList<LoopVariableOptimizerConstraint>>: move_to_new_storage(&self, dst: Ptr<FunctionalList<LoopVariableOptimizerConstraint>>, src: Ptr<FunctionalList<LoopVariableOptimizerConstraint>>, src_end: Ptr<FunctionalList<LoopVariableOptimizerConstraint>>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<InductionVariableBound> as MoveToNewStoragePhiRewire<InductionVariableBound>: move_to_new_storage(&self, dst: Ptr<InductionVariableBound>, src: Ptr<InductionVariableBound>, src_end: Ptr<InductionVariableBound>) = Self::move_to_new_storage_with_src_end);
rt::forward!(InstructionOperandVector as MoveToNewStoragePhiRewire<InstructionOperand>: move_to_new_storage(&self, dst: Ptr<InstructionOperand>, src: Ptr<InstructionOperand>, src_end: Ptr<InstructionOperand>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ActiveLiveRange> as MoveToNewStoragePhiRewire<ActiveLiveRange>: move_to_new_storage(&self, dst: Ptr<ActiveLiveRange>, src: Ptr<ActiveLiveRange>, src_end: Ptr<ActiveLiveRange>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<InactiveLiveRange> as MoveToNewStoragePhiRewire<InactiveLiveRange>: move_to_new_storage(&self, dst: Ptr<InactiveLiveRange>, src: Ptr<InactiveLiveRange>, src_end: Ptr<InactiveLiveRange>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<BlockStart> as MoveToNewStoragePhiRewire<BlockStart>: move_to_new_storage(&self, dst: Ptr<BlockStart>, src: Ptr<BlockStart>, src_end: Ptr<BlockStart>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<MapRef> as MoveToNewStoragePhiRewire<MapRef>: move_to_new_storage(&self, dst: Ptr<MapRef>, src: Ptr<MapRef>, src_end: Ptr<MapRef>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<NodeOrigin> as MoveToNewStoragePhiRewire<NodeOrigin>: move_to_new_storage(&self, dst: Ptr<NodeOrigin>, src: Ptr<NodeOrigin>, src_end: Ptr<NodeOrigin>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<OptionalObjectRef> as MoveToNewStoragePhiRewire<OptionalObjectRef>: move_to_new_storage(&self, dst: Ptr<OptionalObjectRef>, src: Ptr<OptionalObjectRef>, src_end: Ptr<OptionalObjectRef>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<PushParameter> as MoveToNewStoragePhiRewire<PushParameter>: move_to_new_storage(&self, dst: Ptr<PushParameter>, src: Ptr<PushParameter>, src_end: Ptr<PushParameter>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<DelayedReference> as MoveToNewStoragePhiRewire<DelayedReference>: move_to_new_storage(&self, dst: Ptr<DelayedReference>, src: Ptr<DelayedReference>, src_end: Ptr<DelayedReference>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<InstructionConstraint> as MoveToNewStoragePhiRewire<InstructionConstraint>: move_to_new_storage(&self, dst: Ptr<InstructionConstraint>, src: Ptr<InstructionConstraint>, src_end: Ptr<InstructionConstraint>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<RepresentationSelectorNodeInfo> as MoveToNewStoragePhiRewire<RepresentationSelectorNodeInfo>: move_to_new_storage(&self, dst: Ptr<RepresentationSelectorNodeInfo>, src: Ptr<RepresentationSelectorNodeInfo>, src_end: Ptr<RepresentationSelectorNodeInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ResumeJumpTarget> as MoveToNewStoragePhiRewire<ResumeJumpTarget>: move_to_new_storage(&self, dst: Ptr<ResumeJumpTarget>, src: Ptr<ResumeJumpTarget>, src_end: Ptr<ResumeJumpTarget>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<RpoNumber> as MoveToNewStoragePhiRewire<RpoNumber>: move_to_new_storage(&self, dst: Ptr<RpoNumber>, src: Ptr<RpoNumber>, src_end: Ptr<RpoNumber>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SchedulerData> as MoveToNewStoragePhiRewire<SchedulerData>: move_to_new_storage(&self, dst: Ptr<SchedulerData>, src: Ptr<SchedulerData>, src_end: Ptr<SchedulerData>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<PerNodeData> as MoveToNewStoragePhiRewire<PerNodeData>: move_to_new_storage(&self, dst: Ptr<PerNodeData>, src: Ptr<PerNodeData>, src_end: Ptr<PerNodeData>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SpecialRPONumbererLoopInfo> as MoveToNewStoragePhiRewire<SpecialRPONumbererLoopInfo>: move_to_new_storage(&self, dst: Ptr<SpecialRPONumbererLoopInfo>, src: Ptr<SpecialRPONumbererLoopInfo>, src_end: Ptr<SpecialRPONumbererLoopInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SpecialRPONumbererSpecialRPOStackFrame> as MoveToNewStoragePhiRewire<SpecialRPONumbererSpecialRPOStackFrame>: move_to_new_storage(&self, dst: Ptr<SpecialRPONumbererSpecialRPOStackFrame>, src: Ptr<SpecialRPONumbererSpecialRPOStackFrame>, src_end: Ptr<SpecialRPONumbererSpecialRPOStackFrame>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<StateValueDescriptor> as MoveToNewStoragePhiRewire<StateValueDescriptor>: move_to_new_storage(&self, dst: Ptr<StateValueDescriptor>, src: Ptr<StateValueDescriptor>, src_end: Ptr<StateValueDescriptor>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<TempLoopInfo> as MoveToNewStoragePhiRewire<TempLoopInfo>: move_to_new_storage(&self, dst: Ptr<TempLoopInfo>, src: Ptr<TempLoopInfo>, src_end: Ptr<TempLoopInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<TurbolizerInstructionStartInfo> as MoveToNewStoragePhiRewire<TurbolizerInstructionStartInfo>: move_to_new_storage(&self, dst: Ptr<TurbolizerInstructionStartInfo>, src: Ptr<TurbolizerInstructionStartInfo>, src_end: Ptr<TurbolizerInstructionStartInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<UseInterval> as MoveToNewStoragePhiRewire<UseInterval>: move_to_new_storage(&self, dst: Ptr<UseInterval>, src: Ptr<UseInterval>, src_end: Ptr<UseInterval>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<escape_analysis::Variable> as MoveToNewStoragePhiRewire<escape_analysis::Variable>: move_to_new_storage(&self, dst: Ptr<escape_analysis::Variable>, src: Ptr<escape_analysis::Variable>, src_end: Ptr<escape_analysis::Variable>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<StackNode> as MoveToNewStoragePhiRewire<StackNode>: move_to_new_storage(&self, dst: Ptr<StackNode>, src: Ptr<StackNode>, src_end: Ptr<StackNode>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<BlockIndex> as MoveToNewStoragePhiRewire<BlockIndex>: move_to_new_storage(&self, dst: Ptr<BlockIndex>, src: Ptr<BlockIndex>, src_end: Ptr<BlockIndex>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<MultiUserBits> as MoveToNewStoragePhiRewire<MultiUserBits>: move_to_new_storage(&self, dst: Ptr<MultiUserBits>, src: Ptr<MultiUserBits>, src_end: Ptr<MultiUserBits>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy> MoveToNewStoragePhiRewire<BlockToClone<T>> for ZoneVector<BlockToClone<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<BlockToClone<T>>,
        src: Ptr<BlockToClone<T>>,
        src_end: Ptr<BlockToClone<T>>,
    ) {
        ZoneVector::<BlockToClone<T>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

rt::forward!(ZoneVector<MapMaskAndOr> as MoveToNewStoragePhiRewire<MapMaskAndOr>: move_to_new_storage(&self, dst: Ptr<MapMaskAndOr>, src: Ptr<MapMaskAndOr>, src_end: Ptr<MapMaskAndOr>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<MaybeRegisterRepresentation> as MoveToNewStoragePhiRewire<MaybeRegisterRepresentation>: move_to_new_storage(&self, dst: Ptr<MaybeRegisterRepresentation>, src: Ptr<MaybeRegisterRepresentation>, src_end: Ptr<MaybeRegisterRepresentation>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<OpIndex> as MoveToNewStoragePhiRewire<OpIndex>: move_to_new_storage(&self, dst: Ptr<OpIndex>, src: Ptr<OpIndex>, src_end: Ptr<OpIndex>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy, U: Copy, V: Copy> MoveToNewStoragePhiRewire<LogEntry<T, U, V>> for ZoneVector<LogEntry<T, U, V>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<LogEntry<T, U, V>>,
        src: Ptr<LogEntry<T, U, V>>,
        src_end: Ptr<LogEntry<T, U, V>>,
    ) {
        ZoneVector::<LogEntry<T, U, V>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

impl<T: Copy, U: Copy> MoveToNewStoragePhiRewire<SnapshotTableSnapshot<T, U>>
    for ZoneVector<SnapshotTableSnapshot<T, U>>
{
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<SnapshotTableSnapshot<T, U>>,
        src: Ptr<SnapshotTableSnapshot<T, U>>,
        src_end: Ptr<SnapshotTableSnapshot<T, U>>,
    ) {
        ZoneVector::<SnapshotTableSnapshot<T, U>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

impl MoveToNewStoragePhiRewire<MaybeSnapshot<Ptr<ValueNode>>> for ZoneVector<MaybeSnapshot<Ptr<ValueNode>>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<MaybeSnapshot<Ptr<ValueNode>>>,
        src: Ptr<MaybeSnapshot<Ptr<ValueNode>>>,
        src_end: Ptr<MaybeSnapshot<Ptr<ValueNode>>>,
    ) {
        ZoneVector::<MaybeSnapshot<Ptr<ValueNode>>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

impl<T: Copy, U: Copy> MoveToNewStoragePhiRewire<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>
    for ZoneVector<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>
{
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>,
        src: Ptr<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>,
        src_end: Ptr<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>,
    ) {
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::move_to_new_storage_with_src_end(
            self, dst, src, src_end,
        )
    }
}

rt::forward!(ZoneVector<StoreObservability> as MoveToNewStoragePhiRewire<StoreObservability>: move_to_new_storage(&self, dst: Ptr<StoreObservability>, src: Ptr<StoreObservability>, src_end: Ptr<StoreObservability>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ElidedStringPart> as MoveToNewStoragePhiRewire<ElidedStringPart>: move_to_new_storage(&self, dst: Ptr<ElidedStringPart>, src: Ptr<ElidedStringPart>, src_end: Ptr<ElidedStringPart>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SwitchOpCase> as MoveToNewStoragePhiRewire<SwitchOpCase>: move_to_new_storage(&self, dst: Ptr<SwitchOpCase>, src: Ptr<SwitchOpCase>, src_end: Ptr<SwitchOpCase>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<Type> as MoveToNewStoragePhiRewire<Type>: move_to_new_storage(&self, dst: Ptr<Type>, src: Ptr<Type>, src_end: Ptr<Type>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy> MoveToNewStoragePhiRewire<V<T>> for ZoneVector<V<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(&self, dst: Ptr<V<T>>, src: Ptr<V<T>>, src_end: Ptr<V<T>>) {
        ZoneVector::<V<T>>::move_to_new_storage_with_src_end(self, dst, src, src_end)
    }
}

rt::forward!(ZoneVector<DeferredCommandsEntry> as MoveToNewStoragePhiRewire<DeferredCommandsEntry>: move_to_new_storage(&self, dst: Ptr<DeferredCommandsEntry>, src: Ptr<DeferredCommandsEntry>, src_end: Ptr<DeferredCommandsEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<BytecodeLabel> as MoveToNewStoragePhiRewire<BytecodeLabel>: move_to_new_storage(&self, dst: Ptr<BytecodeLabel>, src: Ptr<BytecodeLabel>, src_end: Ptr<BytecodeLabel>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ConstantArrayBuilderEntry> as MoveToNewStoragePhiRewire<ConstantArrayBuilderEntry>: move_to_new_storage(&self, dst: Ptr<ConstantArrayBuilderEntry>, src: Ptr<ConstantArrayBuilderEntry>, src_end: Ptr<ConstantArrayBuilderEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<HandlerTableBuilderEntry> as MoveToNewStoragePhiRewire<HandlerTableBuilderEntry>: move_to_new_storage(&self, dst: Ptr<HandlerTableBuilderEntry>, src: Ptr<HandlerTableBuilderEntry>, src_end: Ptr<HandlerTableBuilderEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<BranchThreaderUse> as MoveToNewStoragePhiRewire<BranchThreaderUse>: move_to_new_storage(&self, dst: Ptr<BranchThreaderUse>, src: Ptr<BranchThreaderUse>, src_end: Ptr<BranchThreaderUse>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<EscapeAnalysisDataLoopHeader> as MoveToNewStoragePhiRewire<EscapeAnalysisDataLoopHeader>: move_to_new_storage(&self, dst: Ptr<EscapeAnalysisDataLoopHeader>, src: Ptr<EscapeAnalysisDataLoopHeader>, src_end: Ptr<EscapeAnalysisDataLoopHeader>) = Self::move_to_new_storage_with_src_end);
rt::forward!(MaglevPeelableLoops as MoveToNewStoragePhiRewire<MaglevLoopPeelInfo>: move_to_new_storage(&self, dst: Ptr<MaglevLoopPeelInfo>, src: Ptr<MaglevLoopPeelInfo>, src_end: Ptr<MaglevLoopPeelInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ExitEdge> as MoveToNewStoragePhiRewire<ExitEdge>: move_to_new_storage(&self, dst: Ptr<ExitEdge>, src: Ptr<ExitEdge>, src_end: Ptr<ExitEdge>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<BlockPatch> as MoveToNewStoragePhiRewire<BlockPatch>: move_to_new_storage(&self, dst: Ptr<BlockPatch>, src: Ptr<BlockPatch>, src_end: Ptr<BlockPatch>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WorkItem> as MoveToNewStoragePhiRewire<WorkItem>: move_to_new_storage(&self, dst: Ptr<WorkItem>, src: Ptr<WorkItem>, src_end: Ptr<WorkItem>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<TrappingInstructionData> as MoveToNewStoragePhiRewire<TrappingInstructionData>: move_to_new_storage(&self, dst: Ptr<TrappingInstructionData>, src: Ptr<TrappingInstructionData>, src_end: Ptr<TrappingInstructionData>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<LiftoffCompilerHandlerInfo> as MoveToNewStoragePhiRewire<LiftoffCompilerHandlerInfo>: move_to_new_storage(&self, dst: Ptr<LiftoffCompilerHandlerInfo>, src: Ptr<LiftoffCompilerHandlerInfo>, src_end: Ptr<LiftoffCompilerHandlerInfo>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<SpilledRegistersForInspectionEntry> as MoveToNewStoragePhiRewire<SpilledRegistersForInspectionEntry>: move_to_new_storage(&self, dst: Ptr<SpilledRegistersForInspectionEntry>, src: Ptr<SpilledRegistersForInspectionEntry>, src_end: Ptr<SpilledRegistersForInspectionEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ModuleTypeIndex> as MoveToNewStoragePhiRewire<ModuleTypeIndex>: move_to_new_storage(&self, dst: Ptr<ModuleTypeIndex>, src: Ptr<ModuleTypeIndex>, src_end: Ptr<ModuleTypeIndex>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<TypeDefinition> as MoveToNewStoragePhiRewire<TypeDefinition>: move_to_new_storage(&self, dst: Ptr<TypeDefinition>, src: Ptr<TypeDefinition>, src_end: Ptr<TypeDefinition>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<ValueType> as MoveToNewStoragePhiRewire<ValueType>: move_to_new_storage(&self, dst: Ptr<ValueType>, src: Ptr<ValueType>, src_end: Ptr<ValueType>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmCodeRange> as MoveToNewStoragePhiRewire<WasmCodeRange>: move_to_new_storage(&self, dst: Ptr<WasmCodeRange>, src: Ptr<WasmCodeRange>, src_end: Ptr<WasmCodeRange>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<DirectCallIndex> as MoveToNewStoragePhiRewire<DirectCallIndex>: move_to_new_storage(&self, dst: Ptr<DirectCallIndex>, src: Ptr<DirectCallIndex>, src_end: Ptr<DirectCallIndex>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmInitExpr> as MoveToNewStoragePhiRewire<WasmInitExpr>: move_to_new_storage(&self, dst: Ptr<WasmInitExpr>, src: Ptr<WasmInitExpr>, src_end: Ptr<WasmInitExpr>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmModuleBuilderRecGroup> as MoveToNewStoragePhiRewire<WasmModuleBuilderRecGroup>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderRecGroup>, src: Ptr<WasmModuleBuilderRecGroup>, src_end: Ptr<WasmModuleBuilderRecGroup>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmElemSegmentEntry> as MoveToNewStoragePhiRewire<WasmElemSegmentEntry>: move_to_new_storage(&self, dst: Ptr<WasmElemSegmentEntry>, src: Ptr<WasmElemSegmentEntry>, src_end: Ptr<WasmElemSegmentEntry>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmModuleBuilderWasmExport> as MoveToNewStoragePhiRewire<WasmModuleBuilderWasmExport>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmExport>, src: Ptr<WasmModuleBuilderWasmExport>, src_end: Ptr<WasmModuleBuilderWasmExport>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmFunctionImport> as MoveToNewStoragePhiRewire<WasmFunctionImport>: move_to_new_storage(&self, dst: Ptr<WasmFunctionImport>, src: Ptr<WasmFunctionImport>, src_end: Ptr<WasmFunctionImport>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmModuleBuilderWasmGlobal> as MoveToNewStoragePhiRewire<WasmModuleBuilderWasmGlobal>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmGlobal>, src: Ptr<WasmModuleBuilderWasmGlobal>, src_end: Ptr<WasmModuleBuilderWasmGlobal>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmGlobalImport> as MoveToNewStoragePhiRewire<WasmGlobalImport>: move_to_new_storage(&self, dst: Ptr<WasmGlobalImport>, src: Ptr<WasmGlobalImport>, src_end: Ptr<WasmGlobalImport>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmModuleBuilderWasmMemory> as MoveToNewStoragePhiRewire<WasmModuleBuilderWasmMemory>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmMemory>, src: Ptr<WasmModuleBuilderWasmMemory>, src_end: Ptr<WasmModuleBuilderWasmMemory>) = Self::move_to_new_storage_with_src_end);
rt::forward!(ZoneVector<WasmModuleBuilderWasmTable> as MoveToNewStoragePhiRewire<WasmModuleBuilderWasmTable>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmTable>, src: Ptr<WasmModuleBuilderWasmTable>, src_end: Ptr<WasmModuleBuilderWasmTable>) = Self::move_to_new_storage_with_src_end);

impl<T: Copy, U: Copy> MoveToNewStoragePhiRewire<pair<T, U>> for ZoneVector<pair<T, U>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(&self, dst: Ptr<pair<T, U>>, src: Ptr<pair<T, U>>, src_end: Ptr<pair<T, U>>) {
        ZoneVector::<pair<T, U>>::move_to_new_storage_with_src_end_ptr(self, dst, src, src_end)
    }
}

impl<T: Copy> MoveToNewStoragePhiRewire<ZoneVector<T>> for ZoneVector<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(
        &self,
        dst: Ptr<ZoneVector<T>>,
        src: Ptr<ZoneVector<T>>,
        src_end: Ptr<ZoneVector<T>>,
    ) {
        ZoneVector::<ZoneVector<T>>::move_to_new_storage_with_src_end_ptr(self, dst, src, src_end)
    }
}

rt::forward!(DeoptimizationVector as MoveToNewStoragePhiRewire<DeoptimizationEntry>: move_to_new_storage(&self, dst: Ptr<DeoptimizationEntry>, src: Ptr<DeoptimizationEntry>, src_end: Ptr<DeoptimizationEntry>) = Self::move_to_new_storage_with_src_end_ptr);
rt::forward!(ZoneVector<ElementAccessInfo> as MoveToNewStoragePhiRewire<ElementAccessInfo>: move_to_new_storage(&self, dst: Ptr<ElementAccessInfo>, src: Ptr<ElementAccessInfo>, src_end: Ptr<ElementAccessInfo>) = Self::move_to_new_storage_with_src_end_ptr);
rt::forward!(ZoneVector<LoopInfo> as MoveToNewStoragePhiRewire<LoopInfo>: move_to_new_storage(&self, dst: Ptr<LoopInfo>, src: Ptr<LoopInfo>, src_end: Ptr<LoopInfo>) = Self::move_to_new_storage_with_src_end_ptr);
rt::forward!(ZoneVector<LoopTreeLoop> as MoveToNewStoragePhiRewire<LoopTreeLoop>: move_to_new_storage(&self, dst: Ptr<LoopTreeLoop>, src: Ptr<LoopTreeLoop>, src_end: Ptr<LoopTreeLoop>) = Self::move_to_new_storage_with_src_end_ptr);
rt::forward!(ZoneVector<PropertyAccessInfo> as MoveToNewStoragePhiRewire<PropertyAccessInfo>: move_to_new_storage(&self, dst: Ptr<PropertyAccessInfo>, src: Ptr<PropertyAccessInfo>, src_end: Ptr<PropertyAccessInfo>) = Self::move_to_new_storage_with_src_end_ptr);
rt::forward!(ZoneVector<WasmModuleBuilderWasmDataSegment> as MoveToNewStoragePhiRewire<WasmModuleBuilderWasmDataSegment>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmDataSegment>, src: Ptr<WasmModuleBuilderWasmDataSegment>, src_end: Ptr<WasmModuleBuilderWasmDataSegment>) = Self::move_to_new_storage_with_src_end_ptr);
rt::forward!(ZoneVector<WasmModuleBuilderWasmElemSegment> as MoveToNewStoragePhiRewire<WasmModuleBuilderWasmElemSegment>: move_to_new_storage(&self, dst: Ptr<WasmModuleBuilderWasmElemSegment>, src: Ptr<WasmModuleBuilderWasmElemSegment>, src_end: Ptr<WasmModuleBuilderWasmElemSegment>) = Self::move_to_new_storage_with_src_end_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as MoveToNewStoragePhiRewire<CopyAssignable>: move_to_new_storage(&self, dst: Ptr<CopyAssignable>, src: Ptr<CopyAssignable>, src_end: Ptr<CopyAssignable>) = Self::move_to_new_storage_with_src_end_copy_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as MoveToNewStoragePhiRewire<MoveAssignable>: move_to_new_storage(&self, dst: Ptr<MoveAssignable>, src: Ptr<MoveAssignable>, src_end: Ptr<MoveAssignable>) = Self::move_to_new_storage_with_src_end_move_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as MoveToNewStoragePhiRewire<NotAssignable>: move_to_new_storage(&self, dst: Ptr<NotAssignable>, src: Ptr<NotAssignable>, src_end: Ptr<NotAssignable>) = Self::move_to_new_storage_with_src_end_not_assignable);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> as MoveToNewStoragePhiRewire<TurboshaftSpecialRPONumbererLoopInfo>: move_to_new_storage(&self, dst: Ptr<TurboshaftSpecialRPONumbererLoopInfo>, src: Ptr<TurboshaftSpecialRPONumbererLoopInfo>, src_end: Ptr<TurboshaftSpecialRPONumbererLoopInfo>) = Self::move_to_new_storage_with_src_end_loop_info);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> as MoveToNewStoragePhiRewire<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>: move_to_new_storage(&self, dst: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>, src: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>, src_end: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>) = Self::move_to_new_storage_with_src_end_special_rpo_stack_frame);

pub trait MovingOverwrite<A0>: Sized {
    unsafe fn moving_overwrite(&self, dst: Ptr<A0>, src: Ptr<A0>);
}

pub trait MoveToNewStoragePhiRewire<T>: Sized {
    unsafe fn move_to_new_storage(&self, dst: Ptr<T>, src: Ptr<T>, src_end: Ptr<T>);
}

#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as Erase<CopyAssignable>: erase(&self, first: Ptr<CopyAssignable>, count: usize) -> Ptr<CopyAssignable> = Self::erase_with_count_copy_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as Erase<MoveAssignable>: erase(&self, first: Ptr<MoveAssignable>, count: usize) -> Ptr<MoveAssignable> = Self::erase_with_count_move_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as Erase<NotAssignable>: erase(&self, first: Ptr<NotAssignable>, count: usize) -> Ptr<NotAssignable> = Self::erase_with_count_not_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as Erase<Trivial>: erase(&self, first: Ptr<Trivial>, count: usize) -> Ptr<Trivial> = Self::erase_with_count);

impl<T: Copy> Erase<Ptr<T>> for ZoneVector<Ptr<T>> {
    #[inline(always)]
    unsafe fn erase(&self, first: Ptr<Ptr<T>>, count: usize) -> Ptr<Ptr<T>> {
        ZoneVector::<Ptr<T>>::erase_with_count(self, first, count)
    }
}

rt::forward!(ZoneVector<ActiveLiveRange> as Erase<ActiveLiveRange>: erase(&self, first: Ptr<ActiveLiveRange>, count: usize) -> Ptr<ActiveLiveRange> = Self::erase_with_count);
rt::forward!(ZoneVector<InactiveLiveRange> as Erase<InactiveLiveRange>: erase(&self, first: Ptr<InactiveLiveRange>, count: usize) -> Ptr<InactiveLiveRange> = Self::erase_with_count);
rt::forward!(ZoneVector<MapRef> as Erase<MapRef>: erase(&self, first: Ptr<MapRef>, count: usize) -> Ptr<MapRef> = Self::erase_with_count);
rt::forward!(ZoneVector<escape_analysis::Variable> as Erase<escape_analysis::Variable>: erase(&self, first: Ptr<escape_analysis::Variable>, count: usize) -> Ptr<escape_analysis::Variable> = Self::erase_with_count);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as EmplaceAt<MoveAssignable>: emplace_at(&self, target: Ptr<MoveAssignable>, other: Ptr<MoveAssignable>) = Self::emplace_at_move_assignable_move);

impl<T: Copy> EmplaceAt<ZoneVector<T>> for ZoneVector<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn emplace_at(&self, target: Ptr<ZoneVector<T>>, other: Ptr<ZoneVector<T>>) {
        ZoneVector::<ZoneVector<T>>::emplace_at_move(self, target, other)
    }
}

rt::forward!(ZoneVector<ElementAccessInfo> as EmplaceAt<ElementAccessInfo>: emplace_at(&self, target: Ptr<ElementAccessInfo>, p1: Ptr<ElementAccessInfo>) = Self::emplace_at_element_access_info_move);
rt::forward!(ZoneVector<LoopInfo> as EmplaceAt<LoopInfo>: emplace_at(&self, target: Ptr<LoopInfo>, p1: Ptr<LoopInfo>) = Self::emplace_at_loop_info_move);
rt::forward!(ZoneVector<LoopTreeLoop> as EmplaceAt<LoopTreeLoop>: emplace_at(&self, target: Ptr<LoopTreeLoop>, p1: Ptr<LoopTreeLoop>) = Self::emplace_at_loop_tree_loop);
rt::forward!(ZoneVector<PropertyAccessInfo> as EmplaceAt<PropertyAccessInfo>: emplace_at(&self, target: Ptr<PropertyAccessInfo>, p1: Ptr<PropertyAccessInfo>) = Self::emplace_at_property_access_info_move);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> as EmplaceAt<TurboshaftSpecialRPONumbererLoopInfo>: emplace_at(&self, target: Ptr<TurboshaftSpecialRPONumbererLoopInfo>, p1: Ptr<TurboshaftSpecialRPONumbererLoopInfo>) = Self::emplace_at_loop_info_move);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> as EmplaceAt<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>: emplace_at(&self, target: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>, p1: Ptr<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>) = Self::emplace_at_special_rpo_stack_frame);
rt::forward!(ZoneVector<WasmModuleBuilderWasmDataSegment> as EmplaceAt<WasmModuleBuilderWasmDataSegment>: emplace_at(&self, target: Ptr<WasmModuleBuilderWasmDataSegment>, p1: Ptr<WasmModuleBuilderWasmDataSegment>) = Self::emplace_at_wasm_data_segment);
rt::forward!(ZoneVector<WasmModuleBuilderWasmElemSegment> as EmplaceAt<WasmModuleBuilderWasmElemSegment>: emplace_at(&self, target: Ptr<WasmModuleBuilderWasmElemSegment>, p1: Ptr<WasmModuleBuilderWasmElemSegment>) = Self::emplace_at_wasm_elem_segment);

pub unsafe fn eq(lhs: Ptr<ZoneVector<u16>>, rhs: Ptr<ZoneVector<u16>>) -> bool {
    equal_with_last2(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
}

pub unsafe fn lt(lhs: Ptr<ZoneVector<u16>>, rhs: Ptr<ZoneVector<u16>>) -> bool {
    lexicographical_compare(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet<T, GetIntrusiveSetIndex> {
    pub base: IntrusiveSet<T, GetIntrusiveSetIndex>,
}

rt::derives!([T: Copy, GetIntrusiveSetIndex: Copy] ZoneIntrusiveSet<T, GetIntrusiveSetIndex>, base: IntrusiveSet<T, GetIntrusiveSetIndex>);

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_2 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_3 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >,
>;

pub type ZoneIntrusiveSetVariable_4 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_5 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >,
>;

pub type ZoneIntrusiveSetVariable_6 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_7 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_8 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_9 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type ZoneIntrusiveSetVariable_10 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_11 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >,
>;

pub type ZoneIntrusiveSetVariable_12 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_13 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_14 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >,
>;

pub type ZoneIntrusiveSetVariable_15 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type ZoneIntrusiveSetVariable_16 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_17 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_18 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneIntrusiveSetVariable_19 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type ZoneIntrusiveSetVariable_20 = ZoneIntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    ZoneIntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, index_functor: GetIntrusiveSetIndex) {
        IntrusiveSet::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>::construct(
            self,
            Ptr::to(&mut ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::new(zone)),
            index_functor,
        );
    }
}

/// A wrapper subclass for std::deque to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneDeque<T> {
    pub base: DequeRecyclingZoneAllocator<T>,
}

rt::derives!([T: Copy] ZoneDeque<T>, base: DequeRecyclingZoneAllocator<T>);

impl<T: Copy> ZoneDeque<T> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: rt::room::<DequeRecyclingZoneAllocator<T>>() };
        DequeRecyclingZoneAllocator::<T>::construct_move(&this, other.cast());
        this
    }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) {
        DequeRecyclingZoneAllocator::<T>::destroy::<N, M>(self);
    }

    /// Constructs an empty deque.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        let mut this = Self { base: rt::room::<DequeRecyclingZoneAllocator<T>>() };
        DequeRecyclingZoneAllocator::<T>::construct(&this, RecyclingZoneAllocator::<T>::new(zone));
        this
    }
}

pub type ZoneDequeSourceTextModule = ZoneDeque<
    Handle_2<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

pub type NodeDeque = ZoneDeque<Ptr<Node>>;

impl<T: Copy> NewMove for ZoneDeque<T> {
    #[inline(always)]
    unsafe fn new_move(other: Ptr<ZoneDeque<T>>) -> Self { ZoneDeque::<T>::new_move(other) }
}

impl rt::Destroy for ZoneDeque<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<i32>) { ZoneDeque::<i32>::destroy::<128, 128>(&*this) }
}

impl rt::Destroy for ZoneDeque<pair<Ptr<PendingAssessment>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<pair<Ptr<PendingAssessment>, i32>>) {
        ZoneDeque::<pair<Ptr<PendingAssessment>, i32>>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for ZoneDeque<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<usize>) { ZoneDeque::<usize>::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneDequeSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDequeSourceTextModule) { ZoneDequeSourceTextModule::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneDeque<Ptr<BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<Ptr<BasicBlock>>) { ZoneDeque::<Ptr<BasicBlock>>::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneDeque<LoopStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<LoopStackEntry>) { ZoneDeque::<LoopStackEntry>::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneDeque<ExceptionHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<ExceptionHandler>) {
        ZoneDeque::<ExceptionHandler>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for ZoneDeque<IteratorsStates> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<IteratorsStates>) { ZoneDeque::<IteratorsStates>::destroy::<12, 12>(&*this) }
}

impl rt::Destroy for ZoneDeque<DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<DFSStackEntry>) { ZoneDeque::<DFSStackEntry>::destroy::<9, 9>(&*this) }
}

impl rt::Destroy for ZoneDeque<EffectGraphReducerNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<EffectGraphReducerNodeState>) {
        ZoneDeque::<EffectGraphReducerNodeState>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for ZoneDeque<GraphReducerNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<GraphReducerNodeState>) {
        ZoneDeque::<GraphReducerNodeState>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for NodeDeque {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeDeque) { NodeDeque::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneDeque<RepresentationSelectorNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RepresentationSelectorNodeState>) {
        ZoneDeque::<RepresentationSelectorNodeState>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for ZoneDeque<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RpoNumber>) { ZoneDeque::<RpoNumber>::destroy::<128, 128>(&*this) }
}

impl rt::Destroy for ZoneDeque<HandlerTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<HandlerTableEntry>) {
        ZoneDeque::<HandlerTableEntry>::destroy::<64, 64>(&*this)
    }
}

/// A wrapper subclass for std::list to make it easy to construct one
/// that uses a zone allocator.
/// TODO(all): This should be renamed to ZoneList once we got rid of our own
/// home-grown ZoneList that actually is a ZoneVector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneLinkedList<T> {
    pub base: list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] ZoneLinkedList<T>, base: list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>);

impl<T: Copy> ZoneLinkedList<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __list_imp_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>: list::Destroy,
    {
        list_2::<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>::destroy(self);
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        list_2::<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>::construct(self, ZoneAllocator::<T>::new(zone));
    }
}

impl rt::Destroy for ZoneLinkedList<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneLinkedList<u32>) { ZoneLinkedList::<u32>::destroy(&*this) }
}

/// A wrapper subclass for std::forward_list to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneForwardList<T> {
    pub base: forward_list<T, ZoneAllocator<T>, ForwardListBaseSourceTextModule<T>>,
}

rt::derives!([T: Copy] ZoneForwardList<T>, base: forward_list<T, ZoneAllocator<T>, ForwardListBaseSourceTextModule<T>>);

impl<const N: i32> ZoneForwardList<Handle_2<InState<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        forward_list::<
            Handle_2<InState<SourceTextModule, N>>,
            ZoneAllocator<Handle_2<InState<SourceTextModule, N>>>,
            ForwardListBaseSourceTextModule<Handle_2<InState<SourceTextModule, N>>>,
        >::destroy(self);
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self {
            base: forward_list::with_source_text_module(ZoneAllocator::<Handle_2<InState<SourceTextModule, N>>>::new(
                zone,
            )),
        }
    }
}

impl<const N: i32> rt::Destroy for ZoneForwardList<Handle_2<InState<SourceTextModule, N>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneForwardList<Handle_2<InState<SourceTextModule, N>>>) {
        ZoneForwardList::<Handle_2<InState<SourceTextModule, N>>>::destroy(&*this)
    }
}

/// A wrapper subclass for std::priority_queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCallSiteCandidates {
    pub base: priority_queue<Ptr<MaglevCallSiteInfo>, ZoneVector<Ptr<MaglevCallSiteInfo>>, MaglevCallSiteInfoCompare>,
}

rt::derives!(MaglevCallSiteCandidates, base: priority_queue<Ptr<MaglevCallSiteInfo>, ZoneVector<Ptr<MaglevCallSiteInfo>>, MaglevCallSiteInfoCompare>);

impl MaglevCallSiteCandidates {
    /// Constructs an empty list.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        priority_queue::<Ptr<MaglevCallSiteInfo>, ZoneVector<Ptr<MaglevCallSiteInfo>>, MaglevCallSiteInfoCompare>::construct(self, Ptr::to(&mut rt::zeroed!(MaglevCallSiteInfoCompare)), Ptr::to(&mut ZoneVector::<Ptr<MaglevCallSiteInfo>>::new(zone)));
    }
}

/// A wrapper subclass for std::queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneQueue<T> {
    pub base: queue<T, ZoneDeque<T>>,
}

rt::derives!([T: Copy] ZoneQueue<T>, base: queue<T, ZoneDeque<T>>);

impl<T: Copy> ZoneQueue<T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) { queue::<T, ZoneDeque<T>>::destroy::<N, M>(self); }

    /// Constructs an empty queue.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { queue::with_move(Ptr::to(&mut rt::scoped(ZoneDeque::<T>::new(zone)).0)) } }
    }
}

impl rt::Destroy for ZoneQueue<pair<Ptr<PendingAssessment>, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<pair<Ptr<PendingAssessment>, i32>>) {
        ZoneQueue::<pair<Ptr<PendingAssessment>, i32>>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for ZoneQueue<Ptr<BasicBlock>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<Ptr<BasicBlock>>) { ZoneQueue::<Ptr<BasicBlock>>::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneQueue<Ptr<Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<Ptr<Node>>) { ZoneQueue::<Ptr<Node>>::destroy::<64, 64>(&*this) }
}

/// A wrapper subclass for std::stack to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneStack<T> {
    pub base: stack<T, ZoneDeque<T>>,
}

rt::derives!([T: Copy] ZoneStack<T>, base: stack<T, ZoneDeque<T>>);

impl<T: Copy> ZoneStack<T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) { stack::<T, ZoneDeque<T>>::destroy::<N, M>(self); }

    /// Constructs an empty stack.
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { stack::<T, ZoneDeque<T>>::with_move(Ptr::to(&mut rt::scoped(ZoneDeque::<T>::new(zone)).0)) } }
    }
}

pub type ZoneStackSourceTextModule = ZoneStack<
    Handle_2<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

impl rt::Destroy for ZoneStackSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStackSourceTextModule) { ZoneStackSourceTextModule::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneStack<DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<DFSStackEntry>) { ZoneStack::<DFSStackEntry>::destroy::<9, 9>(&*this) }
}

impl rt::Destroy for ZoneStack<Ptr<Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<Ptr<Node>>) { ZoneStack::<Ptr<Node>>::destroy::<64, 64>(&*this) }
}

impl rt::Destroy for ZoneStack<RepresentationSelectorNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RepresentationSelectorNodeState>) {
        ZoneStack::<RepresentationSelectorNodeState>::destroy::<32, 32>(&*this)
    }
}

impl rt::Destroy for ZoneStack<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RpoNumber>) { ZoneStack::<RpoNumber>::destroy::<128, 128>(&*this) }
}

/// A wrapper subclass for std::set to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneSet<K, Compare = less<K>, T = __tree_node<K, K>> {
    pub base: set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>,
    pub _of: PhantomData<(K, Compare, T)>,
}

rt::derives!([K: Copy, Compare: Copy, T: Copy] ZoneSet<K, Compare, T>, base: set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>);

pub type ZoneSetAstModuleRequest =
    ZoneSet<Ptr<AstModuleRequest>, ModuleRequestComparer, __tree_node<Ptr<AstModuleRequest>, Ptr<AstModuleRequest>>>;

pub type ZoneSetBlock = ZoneSet<Ptr<Block>, BlockCmp, __tree_node<Ptr<Block>, Ptr<Block>>>;

impl ZoneSetBlock {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { SetBlock::construct_copy(self, other.cast()); }
}

impl<K: Copy, Compare: Copy, T: Copy> ZoneSet<K, Compare, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>: tree::Destroy<T>,
    {
        set::<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>::destroy::<T>(
            self,
        );
    }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        set::<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>::construct_with_comp_comp(self, rt::zeroed::<Compare>(), ZoneAllocator::<K>::new(zone));
    }
}

pub type ZoneSetI32 = ZoneSet<i32, less<i32>, __tree_node_2<i32>>;

pub type ZoneSetU32 = ZoneSet<u32, less<u32>, __tree_node_2<u32>>;

pub type ZoneSetSourceTextModule = ZoneSet<
    Handle_2<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    __tree_node<Handle_2<SourceTextModule>, Handle_2<SourceTextModule>>,
>;

pub type ZoneSetCodeAssemblerVariableImpl = ZoneSet<
    Ptr<CodeAssemblerVariableImpl>,
    ImplComparator,
    __tree_node<Ptr<CodeAssemblerVariableImpl>, Ptr<CodeAssemblerVariableImpl>>,
>;

pub type ZoneSetInstructionOperand =
    ZoneSet<InstructionOperand, OperandAsKeyLess, __tree_node<InstructionOperand, InstructionOperand>>;

pub type ZoneSetJSInliningHeuristicCandidate = ZoneSet<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
>;

pub type NodeSet = ZoneSet<Ptr<Node>, less<Ptr<Node>>, __tree_node<Ptr<Node>, Ptr<Node>>>;

pub type ZoneSetRpoNumber = ZoneSet<RpoNumber, less<RpoNumber>, __tree_node_2<RpoNumber>>;

pub type ZoneSetOpIndex = ZoneSet<OpIndex, less<OpIndex>, __tree_node_2<OpIndex>>;

pub type StoreInfoSet =
    ZoneSet<StoreLoadInfo<StoreOp>, StoreInfoCompare, __tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>;

impl<K: Copy, Compare: Copy, T: Copy> rt::Destroy for ZoneSet<K, Compare, T>
where
    __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>: tree::Destroy<T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet<K, Compare, T>) { ZoneSet::<K, Compare, T>::destroy(&*this) }
}

/// A wrapper subclass for std::map to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMap<K, V, Compare = less<K>> {
    pub base: MapPairZoneAllocator<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>,
    pub _of: PhantomData<(K, V, Compare)>,
}

rt::derives!([K: Copy, V: Copy, Compare: Copy] ZoneMap<K, V, Compare>, base: MapPairZoneAllocator<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>);

impl<K: Copy, V: Copy, Compare: Copy> ZoneMap<K, V, Compare> {
    #[inline]
    pub unsafe fn destroy(&self) {
        MapPairZoneAllocator::<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>::destroy(self);
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        MapPairZoneAllocator::<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>::construct(
            self,
            rt::zeroed::<Compare>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneMapAstRawString =
    ZoneMap<Ptr<AstRawString>, pair<Ptr<AstRawString>, ScannerLocation>, ImportAttributesKeyComparer>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapLess<K, V> {
    pub base: MapPairZoneAllocator<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>,
    pub _of: PhantomData<(K, V)>,
}

rt::derives!([K: Copy, V: Copy] ZoneMapLess<K, V>, base: MapPairZoneAllocator<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>);

impl ZoneMapLess<i32, i32> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        MapI32I32ZoneAllocator::construct_move(self, other.cast());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<V: Copy> ZoneMapLess<i32, V> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, V>, pair<i32, V>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, V>, pair<i32, V>>>>,
        >: rt::Destroy,
        unique_ptr_2<
            __tree_node_2<__value_type<i32, V>, pair<i32, V>>,
            __tree_deleter<
                __value_type<i32, V>,
                __map_value_compare<i32, pair<i32, V>, less<i32>>,
                ZoneAllocator<pair<i32, V>>,
                ZoneAllocator<__tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
            >,
        >: rt::Destroy,
    {
        MapPairZoneAllocator::<i32, V, less<i32>, __tree_node_2<__value_type<i32, V>, pair<i32, V>>>::assign(
            self,
            other.cast(),
        );
        self.p()
    }
}

impl<K: Copy, V: Copy> ZoneMapLess<K, V> {
    #[inline]
    pub unsafe fn destroy(&self) {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>::construct(
            self,
            rt::zeroed::<less<K>>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

impl<K: Copy, V: Copy> ZoneMap<K, V, less<K>> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        __tree_2<
            __value_type<K, V>,
            __map_value_compare<K, pair<K, V>, less<K>>,
            ZoneAllocator<pair<K, V>>,
            ZoneAllocator<__tree_node<__value_type<K, V>, pair<K, V>>>,
        >: AssignValue<K, V, Ptr<pair<K, V>>> + CopyConstructTree<__tree_node<__value_type<K, V>, pair<K, V>>>,
    {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node<__value_type<K, V>, pair<K, V>>>::assign(self, other.cast());
        self.p()
    }
}

pub type ZoneMapLabel = ZoneMap<array<usize, 4>, Label, less<array<usize, 4>>>;

pub type ZoneMapBranchCondition = ZoneMap<pair<Ptr<Node>, usize>, BranchCondition, less<pair<Ptr<Node>, usize>>>;

pub type ZoneMapNodeWithType = ZoneMap<pair<Ptr<Node>, usize>, NodeWithType, less<pair<Ptr<Node>, usize>>>;

pub type DelayedInsertionMap =
    ZoneMap<pair<Ptr<ParallelMove>, InstructionOperand>, InstructionOperand, DelayedInsertionMapCompare>;

pub type ZoneMapI32 = ZoneMap<tuple<SlotKind, i32, Ptr<rt::c_void>>, i32, less<tuple<SlotKind, i32, Ptr<rt::c_void>>>>;

pub type CharacterClassStrings = ZoneMap<Vector<u32>, Ptr<Tree>, CharacterClassStringLess>;

pub type ZoneMapMapRefZoneVector = ZoneMap<MapRef, ZoneVector<MapRef>, less<MapRef>>;

pub type ZoneMapMapRefZoneCompactSet = ZoneMap<Ptr<Node>, ZoneCompactSet<MapRef>, less<Ptr<Node>>>;

impl<V: Copy> ZoneMap<Ptr<Node>, V, less<Ptr<Node>>> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        __tree_2<
            __value_type<Ptr<Node>, V>,
            __map_value_compare<Ptr<Node>, pair<Ptr<Node>, V>, less<Ptr<Node>>>,
            ZoneAllocator<pair<Ptr<Node>, V>>,
            ZoneAllocator<__tree_node<__value_type<Ptr<Node>, V>, pair<Ptr<Node>, V>>>,
        >: CopyConstructTree<__tree_node<__value_type<Ptr<Node>, V>, pair<Ptr<Node>, V>>>,
    {
        MapPairZoneAllocator::<
            Ptr<Node>,
            V,
            less<Ptr<Node>>,
            __tree_node<__value_type<Ptr<Node>, V>, pair<Ptr<Node>, V>>,
        >::construct_copy(self, other.cast());
    }
}

pub type ZoneMapNodeFieldInfo =
    ZoneMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>, less<Ptr<Node>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapNodeFieldOrElementValue {
    pub base: MapNodePersistentMapNodeFieldOrElementValue,
}

rt::derives!(ZoneMapNodeFieldOrElementValue, base: MapNodePersistentMapNodeFieldOrElementValue);

impl ZoneMap<Ptr<ValueNode>, BoundsCheckInfo> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { MapBoundsCheckInfo::construct_move(self, other.cast()); }
}

pub type ZoneMapI32ZoneList =
    ZoneMap<Ptr<Capture>, Ptr<ZoneList<i32>>, CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>>;

pub type ZoneMapI32ZoneList_2 =
    ZoneMap<Ptr<Capture>, Ptr<ZoneList<i32>>, CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>>;

pub type ZoneMapI32ZoneList_3 =
    ZoneMap<Ptr<Capture>, Ptr<ZoneList<i32>>, CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>>;

pub type ZoneMapI32ZoneList_4 =
    ZoneMap<Ptr<Capture>, Ptr<ZoneList<i32>>, CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>>;

impl<K: Copy, V: Copy, Compare: Copy> rt::Destroy for ZoneMap<K, V, Compare> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneMap<K, V, Compare>) { ZoneMap::<K, V, Compare>::destroy(&*this) }
}

impl rt::Destroy for ZoneMapLess<u32, MovableLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneMapLess<u32, MovableLabel>) { ZoneMapLess::<u32, MovableLabel>::destroy(&*this) }
}

/// A wrapper subclass for std::unordered_map to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedMap<K, V, Hash, KeyEqual = equal_to<K>> {
    pub base: UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>,
    pub _of: PhantomData<(K, V, Hash, KeyEqual)>,
}

rt::derives!([K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy] ZoneUnorderedMap<K, V, Hash, KeyEqual>, base: UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>);

impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(&self) { UnorderedMapPairZoneAllocator::<K, V, Hash, KeyEqual>::destroy(self); }

    #[inline]
    pub unsafe fn destroy_2(&self) { UnorderedMapPairZoneAllocator::<K, V, Hash, KeyEqual>::destroy_2(self); }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, bucket_count: usize) {
        UnorderedMapPairZoneAllocator::<K, V, Hash, KeyEqual>::construct(
            self,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneUnorderedMapSimd128ReplaceLaneOp =
    ZoneUnorderedMap<Ptr<LoadOp>, Ptr<Simd128ReplaceLaneOp>, hash<Ptr<LoadOp>>, equal_to<Ptr<LoadOp>>>;

pub type ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp = ZoneUnorderedMap<
    Ptr<Simd128ReplaceLaneOp>,
    OpIndex,
    hash<Ptr<Simd128ReplaceLaneOp>>,
    equal_to<Ptr<Simd128ReplaceLaneOp>>,
>;

pub type ZoneUnorderedMapBlock = ZoneUnorderedMap<
    Ptr<maglev_basic_block::BasicBlock>,
    Ptr<Block>,
    hash<Ptr<maglev_basic_block::BasicBlock>>,
    equal_to<Ptr<maglev_basic_block::BasicBlock>>,
>;

pub type ZoneUnorderedMapOpIndexNodeBase =
    ZoneUnorderedMap<Ptr<NodeBase>, OpIndex, hash<Ptr<NodeBase>>, equal_to<Ptr<NodeBase>>>;

pub type ZoneUnorderedMapOpIndexDoublyThreadedList =
    ZoneUnorderedMap<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>, hash<i32>>;

pub type ConstantMap = ZoneUnorderedMap<i32, Constant, hash<i32>>;

pub type ZoneUnorderedMapValueNode = ZoneUnorderedMap<i32, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>, hash<i32>>;

pub type ZoneUnorderedMapNodeIsize = ZoneUnorderedMap<isize, Ptr<Node>, hash<isize>, equal_to<isize>>;

pub type ZoneUnorderedMapNodeI32 =
    ZoneUnorderedMap<pair<i32, i8>, Ptr<Node>, hash<pair<i32, i8>>, equal_to<pair<i32, i8>>>;

pub type ZoneUnorderedMapNodeIsizePair =
    ZoneUnorderedMap<pair<isize, i8>, Ptr<Node>, hash<pair<isize, i8>>, equal_to<pair<isize, i8>>>;

pub type ZoneUnorderedMapNodeValueNode =
    ZoneUnorderedMap<tuple_3<Ptr<ValueNode>>, Ptr<maglev_ir::Node>, hash<tuple_3<Ptr<ValueNode>>>>;

impl ZoneUnorderedMapNodeValueNode {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        UnorderedMapNodeValueNode::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        UnorderedMapNodeValueNode::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        UnorderedMapNodeValueNode::assign(self, other.cast());
        self.p()
    }
}

pub type ZoneUnorderedMapFixedUInt16Array = ZoneUnorderedMap<u32, Handle_2<FixedUInt16Array>, hash<u32>>;

pub type ZoneUnorderedMapCharacterRange = ZoneUnorderedMap<u32, Ptr<ZoneList<CharacterRange>>, hash<u32>>;

pub type ZoneUnorderedMapModuleTypeIndex =
    ZoneUnorderedMap<FunctionSig, ModuleTypeIndex, hash<FunctionSig>, equal_to<FunctionSig>>;

pub type ZoneUnorderedMapBool = ZoneUnorderedMap<Ptr<Node>, bool, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

pub type ZoneUnorderedMapI32 = ZoneUnorderedMap<Ptr<Node>, i32, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

pub type ZoneUnorderedMapNodeVector = ZoneUnorderedMap<Ptr<Node>, NodeVector, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

pub type ZoneUnorderedMapGapJumpRecordRecord =
    ZoneUnorderedMap<RpoNumber, ZoneVector<GapJumpRecordRecord>, RpoNumberHash, equal_to<RpoNumber>>;

pub type ZoneUnorderedMapPackNodeZoneVector =
    ZoneUnorderedMap<OpIndex, ZoneVector<Ptr<PackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapShufflePackNode =
    ZoneUnorderedMap<OpIndex, ZoneVector<Ptr<ShufflePackNode>>, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapPackNode = ZoneUnorderedMap<OpIndex, Ptr<PackNode>, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapBaseData = ZoneUnorderedMap<OpIndex, BaseData, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapValueType = ZoneUnorderedMap<OpIndex, ValueType, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapOpIndexSnapshotTableKey = ZoneUnorderedMap<
    WasmMemoryAddress,
    SnapshotTableKeyOpIndex_2,
    hash<WasmMemoryAddress>,
    equal_to<WasmMemoryAddress>,
>;

pub type ZoneUnorderedMapInlinedAllocation = ZoneUnorderedMap<
    Ptr<InlinedAllocation>,
    Ptr<ZoneUnorderedSetInlinedAllocation>,
    hash<Ptr<InlinedAllocation>>,
    equal_to<Ptr<InlinedAllocation>>,
>;

impl rt::Destroy for ZoneUnorderedMapCharacterRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedMapCharacterRange) { ZoneUnorderedMapCharacterRange::destroy(&*this) }
}

/// A wrapper subclass for std::unordered_set to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedSet<K, Hash, KeyEqual> {
    pub base: unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>,
    pub _of: PhantomData<(K, Hash, KeyEqual)>,
}

rt::derives!([K: Copy, Hash: Copy, KeyEqual: Copy] ZoneUnorderedSet<K, Hash, KeyEqual>, base: unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>);

impl<K: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedSet<K, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(&self) {
        unordered_set::<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>::destroy(
            self,
        );
    }

    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, bucket_count: usize) {
        unordered_set::<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>::construct_with_n_hf(self, bucket_count, Ptr::to(&mut rt::zeroed::<Hash>()), Ptr::to(&mut rt::zeroed::<KeyEqual>()), Ptr::to(&mut ZoneAllocator::<K>::new(zone)));
    }
}

pub type ZoneUnorderedSetOperation = ZoneUnorderedSet<Ptr<Operation>, hash<Ptr<Operation>>, equal_to<Ptr<Operation>>>;

pub type ZoneUnorderedSetString = ZoneUnorderedSet<Handle_2<String>, HandleHash<String>, HandleEqualTo<String>>;

pub type ZoneUnorderedSetSourceTextModule =
    ZoneUnorderedSet<Tagged<SourceTextModule>, ModuleHash, equal_to<Tagged<SourceTextModule>>>;

pub type ZoneUnorderedSetNode = ZoneUnorderedSet<Ptr<Node>, hash<Ptr<Node>>, equal_to<Ptr<Node>>>;

pub type ZoneUnorderedSetOpIndex = ZoneUnorderedSet<OpIndex, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedSetInlinedAllocation =
    ZoneUnorderedSet<Ptr<InlinedAllocation>, hash<Ptr<InlinedAllocation>>, equal_to<Ptr<InlinedAllocation>>>;

impl<K: Copy, Hash: Copy> rt::Destroy for ZoneUnorderedSet<K, Hash, equal_to<K>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedSet<K, Hash, equal_to<K>>) {
        ZoneUnorderedSet::<K, Hash, equal_to<K>>::destroy(&*this)
    }
}

/// A wrapper subclass for std::multimap to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultimap {
    pub base: MultimapSourceTextModuleDescriptorEntry,
}

rt::derives!(ZoneMultimap, base: MultimapSourceTextModuleDescriptorEntry);

impl ZoneMultimap {
    /// Constructs an empty multimap.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        MultimapSourceTextModuleDescriptorEntry::construct_with_comp(
            self,
            rt::zeroed!(AstRawStringComparer),
            ZoneAllocator::new(zone),
        );
    }
}

/// A wrapper subclass for base::SmallVector to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallZoneVector<T, const SIZE: usize> {
    pub base: SmallVectorZoneAllocator<T, SIZE>,
}

rt::derives!([T: Copy, const SIZE: usize] SmallZoneVector<T, SIZE>, base: SmallVectorZoneAllocator<T, SIZE>);

impl<T: Copy, const SIZE: usize> SmallZoneVector<T, SIZE> {
    #[inline]
    pub unsafe fn construct_move<const N: usize>(&self, other: Ptr<Self>)
    where
        SmallVectorZoneAllocator<T, SIZE>: AssignMove,
    {
        SmallVectorZoneAllocator::<T, SIZE>::construct_move::<N>(self, other.cast());
    }

    /// Constructs an empty small vector.
    #[inline]
    pub unsafe fn construct<const N: usize>(&self, zone: Ptr<Zone>) {
        SmallVectorZoneAllocator::<T, SIZE>::construct::<N>(self, ZoneAllocator::<T>::new(zone));
    }

    #[inline]
    pub unsafe fn construct_with_size<const N: usize>(&self, size: usize, zone: Ptr<Zone>)
    where
        SmallVectorZoneAllocator<T, SIZE>: Resize_2,
    {
        SmallVectorZoneAllocator::<T, SIZE>::construct_with_size::<N>(self, size, ZoneAllocator::<T>::new(zone));
    }
}

impl SmallZoneVector<ShuffleWindow, 8> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        SmallVectorZoneAllocator::<ShuffleWindow, 8>::construct_copy(self, other.cast());
    }
}

impl SmallZoneVector<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign_move(self, other.cast());
        self.p()
    }
}

/// Used by SmallZoneMap below. Essentially a closure around placement-new of
/// the "full" fallback ZoneMap. Called once SmallMap grows beyond ARRAY_SIZE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapInit<ZoneMap> {
    pub zone: Ptr<Zone>,
    pub _of: PhantomData<ZoneMap>,
}

pub type ZoneMapInitMigrateMovesDummy = ZoneMapInit<ZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>>>;

pub type ZoneMapInitUsize = ZoneMapInit<ZoneMap<MoveKey, usize, less<MoveKey>>>;

pub type ZoneMapInitChooseOneOfTwoPredecessorStatesDummy =
    ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, ChooseOneOfTwoPredecessorStatesDummy, less<Ptr<TopLevelLiveRange>>>>;

pub type ZoneMapInitI32 = ZoneMapInit<ZoneMap<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>>>;

impl<T: Copy, U: Copy, V: Copy> ZoneMapInit<ZoneMap<T, U, V>> {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { zone, _of: PhantomData } }

    #[inline]
    pub unsafe fn call(self, map: Ptr<ZoneMap<T, U, V>>) { map.construct(self.zone); }
}

/// A wrapper subclass for base::SmallMap to make it easy to construct one that
/// uses a zone-allocated std::map as the fallback once the SmallMap outgrows
/// its inline storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallZoneMap<
    K,
    V,
    Compare = less<K>,
    T = SmallMap_3<ZoneMap<K, V, Compare>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, Compare>>, K, V>,
> {
    pub base: T,
    pub _of: PhantomData<(K, V, Compare)>,
}

rt::derives!([K: Copy, V: Copy, Compare: Copy, T: Copy] SmallZoneMap<K, V, Compare, T>, base: T);

pub type SmallZoneMapMoveKey = SmallZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>, SmallMapMigrateMovesDummy>;

impl<K: Copy, V: Copy, const N: usize>
    SmallZoneMap<
        K,
        V,
        less<K>,
        SmallMap_2<ZoneMap<K, V, less<K>>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, less<K>>>, N, K, V>,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) {
        SmallMap_2::<ZoneMap<K, V, less<K>>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, less<K>>>, N, K, V>::destroy(
            self,
        );
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        SmallMap_2::<ZoneMap<K, V, less<K>>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, less<K>>>, N, K, V>::construct_with_functor(self, ZoneMapInit::<ZoneMap<K, V, less<K>>>::new(zone));
    }
}

impl<K: Copy, V: Copy, Compare: Copy> SmallZoneMap<K, V, Compare> {
    #[inline]
    pub unsafe fn destroy(&self) {
        SmallMap_3::<ZoneMap<K, V, Compare>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, Compare>>, K, V>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        SmallMap_3::<ZoneMap<K, V, Compare>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, Compare>>, K, V>::construct_with_functor(self, ZoneMapInit::<ZoneMap<K, V, Compare>>::new(zone));
    }
}

pub type SmallZoneMapTopLevelLiveRange = SmallZoneMap<
    Ptr<TopLevelLiveRange>,
    ChooseOneOfTwoPredecessorStatesDummy,
    less<Ptr<TopLevelLiveRange>>,
    SmallMapChooseOneOfTwoPredecessorStatesDummy,
>;

pub type RangeRegisterSmallMap =
    SmallZoneMap<Ptr<TopLevelLiveRange>, i32, less<Ptr<TopLevelLiveRange>>, SmallMapI32TopLevelLiveRange>;

impl rt::Destroy for SmallZoneMapMoveKey {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMapMoveKey) { SmallZoneMapMoveKey::destroy(&*this) }
}

impl rt::Destroy for SmallZoneMap<MoveKey, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap<MoveKey, usize>) { <SmallZoneMap<MoveKey, usize>>::destroy(&*this) }
}

impl rt::Destroy for SmallZoneMapTopLevelLiveRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMapTopLevelLiveRange) { SmallZoneMapTopLevelLiveRange::destroy(&*this) }
}

impl rt::Destroy
    for SmallZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SmallZoneMap<
            Ptr<TopLevelLiveRange>,
            ComputeStateFromManyPredecessorsVote,
            TopLevelLiveRangeComparator,
        >,
    ) {
        <SmallZoneMap<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote, TopLevelLiveRangeComparator>>::destroy(&*this)
    }
}

impl rt::Destroy for RangeRegisterSmallMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut RangeRegisterSmallMap) { RangeRegisterSmallMap::destroy(&*this) }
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
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
    >,
    pub _of: PhantomData<(K, V, Hash, KeyEqual)>,
}

rt::derives!([K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy] ZoneAbslFlatHashMap<K, V, Hash, KeyEqual>, base: flat_hash_map<K, V, Hash, KeyEqual, ZoneAllocator<pair<K, V>>, raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>>);

pub type ZoneAbslFlatHashMapI32 =
    ZoneAbslFlatHashMap<Ptr<AstRawString>, i32, HashEqHash<Ptr<AstRawString>>, HashEqEq<Ptr<AstRawString>>>;

impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneAbslFlatHashMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>: POf,
    {
        flat_hash_map::<
            K,
            V,
            Hash,
            KeyEqual,
            ZoneAllocator<pair<K, V>>,
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
        >::destroy::<0>(self);
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, bucket_count: usize)
    where
        FlatHashMapPolicy<K, V>: Value_2<Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
    {
        flat_hash_map::<
            K,
            V,
            Hash,
            KeyEqual,
            ZoneAllocator<pair<K, V>>,
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
        >::construct::<false>(
            self,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMapSourcePosition =
    ZoneAbslFlatHashMap<Ptr<Instruction>, SourcePosition, HashEqHash<Ptr<Instruction>>, HashEqEq<Ptr<Instruction>>>;

pub type ZoneAbslFlatHashMapAllocateOp =
    ZoneAbslFlatHashMap<Ptr<AllocateOp>, Ptr<AllocateOp>, HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>>;

pub type ZoneAbslFlatHashMapU32AllocateOp =
    ZoneAbslFlatHashMap<Ptr<AllocateOp>, u32, HashEqHash<Ptr<AllocateOp>>, HashEqEq<Ptr<AllocateOp>>>;

pub type ZoneAbslFlatHashMapBasicBlockBasicBlock = ZoneAbslFlatHashMap<
    Ptr<maglev_basic_block::BasicBlock>,
    Ptr<maglev_basic_block::BasicBlock>,
    HashEqHash<Ptr<maglev_basic_block::BasicBlock>>,
    HashEqEq<Ptr<maglev_basic_block::BasicBlock>>,
>;

pub type ZoneAbslFlatHashMapOpIndexDoublyThreadedList = ZoneAbslFlatHashMap<
    i32,
    DoublyThreadedList<SnapshotTableKeyOpIndex, late_load_elimination_reducer::OffsetListTraits>,
    Hash<i32>,
    equal_to<i32>,
>;

pub type ZoneAbslFlatHashMapStoreObservability = ZoneAbslFlatHashMap<
    pair<OpIndex, i32>,
    SnapshotTableKeyStoreObservability,
    Hash<pair<OpIndex, i32>>,
    equal_to<pair<OpIndex, i32>>,
>;

pub type ZoneAbslFlatHashMapBasicBlockZoneVector = ZoneAbslFlatHashMap<
    pair<Ptr<ValueNode>, Ptr<ValueNode>>,
    ZoneVector<Ptr<maglev_basic_block::BasicBlock>>,
    Hash<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
    equal_to<pair<Ptr<ValueNode>, Ptr<ValueNode>>>,
>;

pub type ZoneAbslFlatHashMapU32U32 = ZoneAbslFlatHashMap<u32, u32, Hash<u32>, equal_to<u32>>;

impl<K: Copy, V: Copy> ZoneAbslFlatHashMap<K, V, Hash<K>, equal_to<K>> {
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: POf,
    {
        flat_hash_map::<
            K,
            V,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<pair<K, V>>,
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
        >::destroy_2(self);
    }

    #[inline]
    pub unsafe fn destroy_3(&self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>: POf,
    {
        flat_hash_map::<
            K,
            V,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<pair<K, V>>,
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
        >::destroy_3(self);
    }

    #[inline]
    pub unsafe fn construct_zone(&self, zone: Ptr<Zone>, bucket_count: usize)
    where
        FlatHashMapPolicy<K, V>: Value_2<Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
    {
        flat_hash_map::<
            K,
            V,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<pair<K, V>>,
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
        >::construct::<true>(
            self,
            bucket_count,
            rt::zeroed::<Hash<K>>(),
            rt::zeroed::<equal_to<K>>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMapBlockPhis =
    ZoneAbslFlatHashMap<Ptr<Block>, BlockPhis, HashEqHash<Ptr<Block>>, HashEqEq<Ptr<Block>>>;

pub type ZoneAbslFlatHashMapVariable =
    ZoneAbslFlatHashMap<BlockIndex, OptionalVariable, Hash<BlockIndex>, equal_to<BlockIndex>>;

pub type ZoneAbslFlatHashMapOpIndexSnapshotTableKey =
    ZoneAbslFlatHashMap<MemoryAddress, SnapshotTableKeyOpIndex, Hash<MemoryAddress>, equal_to<MemoryAddress>>;

pub type ZoneAbslFlatHashMapOpIndexZoneVector =
    ZoneAbslFlatHashMap<OpIndex, ZoneVector<OpIndex>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapInstructionSelectorSum =
    ZoneAbslFlatHashMap<OpIndex, InstructionSelectorSum, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapBaseData =
    ZoneAbslFlatHashMap<OpIndex, late_load_elimination_reducer::BaseData, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapBlockIndex = ZoneAbslFlatHashMap<OpIndex, BlockIndex, Hash<OpIndex>, equal_to<OpIndex>>;

impl ZoneAbslFlatHashMapBlockIndex {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            base: FlatHashMapBlockIndex::new_move::<false, map_slot_type<OpIndex, BlockIndex>, (), ()>(other.cast()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        FlatHashMapBlockIndex::assign_move(self, other.cast());
        self.p()
    }
}

pub type ZoneAbslFlatHashMapBool =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<bool, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapMapMaskAndOr =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapValueType =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<ValueType, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator =
    ZoneAbslFlatHashMap<OpIndex, Ptr<StringEscapeAnalysisReducerDeduplicator>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapElidedStringPart =
    ZoneAbslFlatHashMap<V<String>, pair<ElidedStringPart, ElidedStringPart>, Hash<V<String>>, equal_to<V<String>>>;

pub type ZoneAbslFlatHashMapPhiPair = ZoneAbslFlatHashMap<
    Ptr<maglev_basic_block::BasicBlock>,
    Ptr<ZoneVector<pair<Ptr<Phi>, Key>>>,
    HashEqHash<Ptr<maglev_basic_block::BasicBlock>>,
    HashEqEq<Ptr<maglev_basic_block::BasicBlock>>,
>;

pub type ZoneAbslFlatHashMapMaybeSnapshot = ZoneAbslFlatHashMap<
    Ptr<maglev_basic_block::BasicBlock>,
    MaybeSnapshot<Ptr<ValueNode>, ObjectField>,
    HashEqHash<Ptr<maglev_basic_block::BasicBlock>>,
    HashEqEq<Ptr<maglev_basic_block::BasicBlock>>,
>;

impl ZoneAbslFlatHashMapBasicBlockBasicBlock {
    #[inline]
    pub unsafe fn destroy_basic_block(&self) { FlatHashMapBasicBlockBasicBlock::destroy_basic_block(self); }

    #[inline]
    pub unsafe fn construct_basic_block(&self, zone: Ptr<Zone>, bucket_count: usize) {
        FlatHashMapBasicBlockBasicBlock::construct_basic_block(
            self,
            bucket_count,
            rt::zeroed!(HashEqHash<Ptr<maglev_basic_block::BasicBlock>>),
            rt::zeroed!(HashEqEq<Ptr<maglev_basic_block::BasicBlock>>),
            ZoneAllocator::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMapRegister =
    ZoneAbslFlatHashMap<Ptr<DeoptFrame>, pair<Register, i32>, HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>>;

pub type ZoneAbslFlatHashMapBasicBlockInlinedAllocation = ZoneAbslFlatHashMap<
    Ptr<InlinedAllocation>,
    Ptr<maglev_basic_block::BasicBlock>,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
>;

pub type Candidates = ZoneAbslFlatHashMap<
    Ptr<InlinedAllocation>,
    CandidateStatus,
    HashEqHash<Ptr<InlinedAllocation>>,
    HashEqEq<Ptr<InlinedAllocation>>,
>;

pub type ZoneAbslFlatHashMapValueNodeLoadTaggedField = ZoneAbslFlatHashMap<
    Ptr<LoadTaggedField>,
    Ptr<ValueNode>,
    HashEqHash<Ptr<LoadTaggedField>>,
    HashEqEq<Ptr<LoadTaggedField>>,
>;

pub type ZoneAbslFlatHashMapSnapshotTableSnapshot = ZoneAbslFlatHashMap<
    Ptr<NodeBase>,
    SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
    HashEqHash<Ptr<NodeBase>>,
    HashEqEq<Ptr<NodeBase>>,
>;

pub type ZoneAbslFlatHashMapKey = ZoneAbslFlatHashMap<ObjectField, Key, Hash<ObjectField>, equal_to<ObjectField>>;

pub type ZoneAbslFlatHashMapValueNodeSnapshotTableKey = ZoneAbslFlatHashMap<
    Ptr<Phi>,
    SnapshotTableKey<Ptr<ValueNode>, NoKeyData>,
    HashEqHash<Ptr<Phi>>,
    HashEqEq<Ptr<Phi>>,
>;

pub type ZoneAbslFlatHashMapPhi = ZoneAbslFlatHashMap<Ptr<Phi>, Ptr<Phi>, HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>>;

pub type ZoneAbslFlatHashMapIsize =
    ZoneAbslFlatHashMap<Ptr<ValueNode>, isize, HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>>;

pub type ZoneAbslFlatHashMapBasicBlockValueNode = ZoneAbslFlatHashMap<
    Ptr<ValueNode>,
    Ptr<maglev_basic_block::BasicBlock>,
    HashEqHash<Ptr<ValueNode>>,
    HashEqEq<Ptr<ValueNode>>,
>;

pub type ZoneAbslFlatHashMapValueNodeValueNode =
    ZoneAbslFlatHashMap<Ptr<ValueNode>, Ptr<ValueNode>, HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>>;

impl<V: Copy, T: Copy> rt::Destroy for ZoneAbslFlatHashMap<Ptr<T>, V, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>>
where
    raw_hash_set<FlatHashMapPolicy<Ptr<T>, V>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>, ZoneAllocator<pair<Ptr<T>, V>>>:
        POf,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashMap<Ptr<T>, V, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>>) {
        ZoneAbslFlatHashMap::<Ptr<T>, V, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>>::destroy(&*this)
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
        raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
    >,
    pub _of: PhantomData<(K, Hash, KeyEqual)>,
}

rt::derives!([K: Copy, Hash: Copy, KeyEqual: Copy] ZoneAbslFlatHashSet<K, Hash, KeyEqual>, base: flat_hash_set<K, Hash, KeyEqual, ZoneAllocator<K>, raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>>);

pub type ZoneAbslFlatHashSetU32 = ZoneAbslFlatHashSet<u32, Hash<u32>, equal_to<u32>>;

impl<K: Copy, Hash: Copy, KeyEqual: Copy> ZoneAbslFlatHashSet<K, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        flat_hash_set<
            K,
            Hash,
            KeyEqual,
            ZoneAllocator<K>,
            raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
        >: Destroy,
    {
        <flat_hash_set<
            K,
            Hash,
            KeyEqual,
            ZoneAllocator<K>,
            raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
        > as Destroy>::destroy(self);
    }

    /// Constructs an empty map.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, bucket_count: usize)
    where
        FlatHashSetPolicy<K>: Value_2<Hash, KeyEqual, ZoneAllocator<K>>,
    {
        flat_hash_set::<
            K,
            Hash,
            KeyEqual,
            ZoneAllocator<K>,
            raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
        >::construct(
            self, bucket_count, rt::zeroed::<Hash>(), rt::zeroed::<KeyEqual>(), ZoneAllocator::<K>::new(zone)
        );
    }
}

pub type ZoneAbslFlatHashSetNone = ZoneAbslFlatHashSet<V<None_>, Hash<V<None_>>, equal_to<V<None_>>>;

pub type ZoneAbslFlatHashSetBasicBlock = ZoneAbslFlatHashSet<
    Ptr<maglev_basic_block::BasicBlock>,
    HashEqHash<Ptr<maglev_basic_block::BasicBlock>>,
    HashEqEq<Ptr<maglev_basic_block::BasicBlock>>,
>;

impl<T: Copy> ZoneAbslFlatHashSet<Ptr<T>, HashEqHash<Ptr<T>>, HashEqEq<Ptr<T>>> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { base: flat_hash_set::new_move::<false, Ptr<T>, (), (), false>(other.cast()), _of: PhantomData }
    }
}

pub type ZoneAbslFlatHashSetDeoptFrame =
    ZoneAbslFlatHashSet<Ptr<DeoptFrame>, HashEqHash<Ptr<DeoptFrame>>, HashEqEq<Ptr<DeoptFrame>>>;

pub type ZoneAbslFlatHashSetPhi = ZoneAbslFlatHashSet<Ptr<Phi>, HashEqHash<Ptr<Phi>>, HashEqEq<Ptr<Phi>>>;

pub type ZoneAbslFlatHashSetValueNode =
    ZoneAbslFlatHashSet<Ptr<ValueNode>, HashEqHash<Ptr<ValueNode>>, HashEqEq<Ptr<ValueNode>>>;

pub type ZoneAbslFlatHashSetVirtualObject =
    ZoneAbslFlatHashSet<Ptr<VirtualObject>, HashEqHash<Ptr<VirtualObject>>, HashEqEq<Ptr<VirtualObject>>>;

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

impl<K: Copy, Hash: Copy, KeyEqual: Copy> rt::Destroy for ZoneAbslFlatHashSet<K, Hash, KeyEqual>
where
    flat_hash_set<
        K,
        Hash,
        KeyEqual,
        ZoneAllocator<K>,
        raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
    >: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSet<K, Hash, KeyEqual>) {
        ZoneAbslFlatHashSet::<K, Hash, KeyEqual>::destroy(&*this)
    }
}

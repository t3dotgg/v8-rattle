// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::include::v8_maybe;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_maybe::{Dtor, NewWithZone, OpAssign};
use crate::lib::absl::types::internal::span::Data;
use crate::lib::algorithm::{equal_with_last2, lexicographical_compare};
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::forward_list::{ForwardListBaseSourceTextModule, forward_list};
use crate::lib::functional::{equal_to, less};
use crate::lib::hash_table::HashTableZoneAllocator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{PushBack, Rbegin, Rbegin_3, Rend, Rend_3, make_reverse_iterator, reverse_iterator};
use crate::lib::list::{ListBFEntry, __list_node, list_2};
use crate::lib::map::{
    MapBoundsCheckInfo, MapI32I32ZoneAllocator, MapNodePersistentMapNodeFieldOrElementValue, MapPairZoneAllocator,
    MultimapSourceTextModuleDescriptorEntry, __map_value_compare,
};
use crate::lib::optional::{OptionalVariable, optional};
use crate::lib::queue::{Empty, Front, PopBack, priority_queue, queue};
use crate::lib::set::{MultisetLiveRange, SetBlock, set};
use crate::lib::stack::{NewMove, stack};
use crate::lib::tree::{CopyAssignTree, CopyConstructTree, __tree_2, __tree_node, __tree_node_2};
use crate::lib::tuple::tuple;
use crate::lib::unordered_map::UnorderedMapPairZoneAllocator;
use crate::lib::unordered_set::unordered_set;
use crate::lib::utility::{AssignMoveWithOther, pair, swap_mut};
use crate::opaque::__value_type;
use crate::src::ast::ast::{ConditionalChainEntry, Expression};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstModuleRequest, AstRawStringComparer, ModuleRequestComparer};
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::hashing::hash;
use crate::src::base::intrusive_set::IntrusiveSet;
use crate::src::base::logging::{check, unimplemented};
use crate::src::base::memcopy::{mem_copy, mem_move};
use crate::src::base::small_map::{
    SmallMapChooseOneOfTwoPredecessorStatesDummy, SmallMapI32TopLevelLiveRange, SmallMapMigrateMovesDummy, SmallMap_2,
};
use crate::src::base::small_vector::{AssignMove, Resize_2, SmallVector, SmallVectorZoneAllocator};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::codegen::compiler;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::access_info::{ElementAccessInfo, PropertyAccessInfo};
use crate::src::compiler::backend::code_generator::{EffectHandlerInfo, TurbolizerInstructionStartInfo};
use crate::src::compiler::backend::instruction::{
    Constant, DeoptimizationEntry, Instruction, InstructionBlock, InstructionOperand, ParallelMove, ReferenceMap,
    RpoNumber, StateValueDescriptor,
};
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector::PushParameter;
use crate::src::compiler::backend::jump_threading::{GapJumpRecordRecord, RpoNumberHash};
use crate::src::compiler::backend::move_optimizer::{MigrateMovesDummy, MoveKey};
use crate::src::compiler::backend::register_allocator::{
    ChooseOneOfTwoPredecessorStatesDummy, DelayedInsertionMapCompare, LiveRange, TopLevelLiveRange,
    UnhandledLiveRangeOrdering, UseInterval,
};
use crate::src::compiler::backend::register_allocator_verifier::{OperandAsKeyLess, PendingAssessment};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::bytecode_analysis::{LoopInfo, LoopStackEntry};
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
use crate::src::compiler::code_assembler::{CodeAssemblerVariable, CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::control_equivalence::DFSStackEntry;
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
use crate::src::compiler::heap_refs::{MapRef, OptionalObjectRef};
use crate::src::compiler::js_inlining_heuristic::{CandidateCompare, JSInliningHeuristicCandidate};
use crate::src::compiler::loop_analysis::LoopTreeLoop;
use crate::src::compiler::node::{Node, UsesConstIterator};
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::{RepresentationSelectorNodeInfo, RepresentationSelectorNodeState};
use crate::src::compiler::simplified_lowering_verifier::PerNodeData;
use crate::src::compiler::turboshaft::late_load_elimination_reducer;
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
    AllocateOp, LoadOp, Operation, Simd128ReplaceLaneOp, Simd128ShuffleOp, StoreOp,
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
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{DemandState, DemandedBytes, MultiUserBits, ShuffleWindow};
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::deoptimizer::frame_translation_builder::{
    FrameTranslationBuilderInstruction, SignedOperand, UnsignedOperand,
};
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
use crate::src::handles::handles::{Handle, HandleEqualTo, HandleHash};
use crate::src::heap::memory_pool::Ctor;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::interpreter::bytecode_label::BytecodeLabel;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::{maglev_basic_block, maglev_ir};
use crate::src::maglev::maglev_graph::{MaglevCallSiteInfoCompare, MaglevLoopPeelInfo};
use crate::src::maglev::maglev_graph_builder::{HandlerTableEntry, MaglevCallSiteInfo};
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, LoadTaggedField, NodeBase, Phi, ValueNode};
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::src::maglev::maglev_loop_peeler::ExitEdge;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
use crate::src::maglev::maglev_regalloc::BlockPatch;
use crate::src::maglev::turbolev_escape_analysis::{CandidateStatus, ObjectField};
use crate::src::objects::fixed_primitive_array::FixedUInt16Array;
use crate::src::objects::module::{InState, InState2, ModuleHash, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::source_text_module::{AsyncEvaluationOrdinalCompare, SourceTextModule};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::regexp::experimental::experimental_compiler::BFEntry;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, CharacterRange, Tree};
use crate::src::regexp::regexp_parser::{CaptureNameLess, ParseMode};
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::turboshaft_graph_interface::BlockPhis;
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_module::TypeDefinition;
use crate::src::wasm::wasm_module_builder::{
    WasmElemSegmentEntry, WasmElemSegmentEntryKind, WasmModuleBuilderRecGroup, WasmModuleBuilderWasmDataSegment,
    WasmModuleBuilderWasmElemSegment,
};
use crate::src::zone::zone::{ConstructWithZone, Zone};
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapBlockIndex, FlatHashMapElidedStringPart, FlatHashMapPolicy, flat_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{POf, Value_2, raw_hash_set};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use std::ptr;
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
use crate::lib::tree::{AssignFromTree, ConstructFromTreeBlock, __tree_node_destructor};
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
    pub zone: *mut Zone,
    pub data: *mut T,
    pub end: *mut T,
    pub capacity: *mut T,
}

pub type IntVector = ZoneVector<i32>;

pub type BasicBlockVector = ZoneVector<*mut BasicBlock>;

pub type CodeAssemblerVariableList = ZoneVector<*mut CodeAssemblerVariable>;

pub type DeoptimizationVector = ZoneVector<DeoptimizationEntry>;

pub type Instructions = ZoneVector<*mut Instruction>;

pub type InstructionBlocks = ZoneVector<*mut InstructionBlock>;

pub type InstructionOperandVector = ZoneVector<InstructionOperand>;

pub type NodeVector = ZoneVector<*mut Node>;

pub type ReferenceMaps = ZoneVector<*mut ReferenceMap>;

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
    *mut LayeredHashMapEntry<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >,
>;

pub type ZoneVectorLayeredHashMapEntry_2 = ZoneVector<
    *mut LayeredHashMapEntry<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type ZoneVectorLayeredHashMapEntry_3 = ZoneVector<
    *mut LayeredHashMapEntry<
        KnownCondition<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

pub type ZoneVectorLogEntry = ZoneVector<LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

pub type MaglevPeelableLoops = ZoneVector<MaglevLoopPeelInfo>;

impl<T: Copy> ZoneVector<T> {
    /// Constructs an empty vector.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { zone, data: ptr::null_mut(), end: ptr::null_mut(), capacity: ptr::null_mut() }
    }

    /// Constructs a new vector and fills it with {size} elements, each
    /// constructed via the default constructor.
    #[inline]
    pub unsafe fn with_size_usize_zone_2(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<T>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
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
    pub unsafe fn with_size_and_def(size: usize, def: T, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<T>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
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
        let mut this = Self { zone, data: ptr::null_mut(), end: ptr::null_mut(), capacity: ptr::null_mut() };
        let size = list.size();
        if size > 0 {
            this.data = Zone::allocate_array::<T>(zone, size);
            Self::copy_to_new_storage_src_2(&raw mut this, this.data, list.begin(), list.end());
        } else {
            this.data = ptr::null_mut();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    /// Constructs a new vector and fills it with the contents of the range
    /// [first, last).
    #[inline]
    pub unsafe fn with_first(mut first: *const T, last: *const T, zone: *mut Zone) -> Self {
        let mut this = Self { zone, data: ptr::null_mut(), end: ptr::null_mut(), capacity: ptr::null_mut() };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 { Zone::allocate_array::<T>(zone, size) } else { ptr::null_mut() };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        // DCHECK_EQ(first, last);
        this
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        Self: Assign,
    {
        (*this).zone = (*other).zone;
        (*this).data = ptr::null_mut();
        (*this).end = ptr::null_mut();
        (*this).capacity = ptr::null_mut();
        <Self as Assign>::assign(this, other);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).zone = ptr::null_mut();
        (*this).data = ptr::null_mut();
        (*this).end = ptr::null_mut();
        (*this).capacity = ptr::null_mut();
        Self::assign_move(this, other);
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn assign_other(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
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
                Self::copy_to_new_storage_src_2(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn assign_other_zone_vector_2(this: *mut Self, other: *const Self) -> *mut Self
    where
        T: Assign,
        Self: EmplaceAt<T, *const T>,
    {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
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
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // DCHECK_NE(this, &other);
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone.is_null() {
            (*this).zone = (*other).zone;
            // DCHECK_EQ(zone, other.zone);
        }
        if !(*this).data.is_null() {}
        (*this).data = (*other).data;
        (*this).end = (*other).end;
        (*this).capacity = (*other).capacity;
        // {other.zone} may stay.
        (*other).capacity = ptr::null_mut();
        (*other).end = ptr::null_mut();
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
    pub unsafe fn data(this: *const Self) -> *const T { (*this).data }

    #[inline]
    // DCHECK_LT(pos, size());
    pub unsafe fn at_mut(this: *mut Self, pos: usize) -> *mut T { (*this).data.add(pos) }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, pos: usize) -> *mut T { Self::at_mut(this, pos) }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn front_mut(this: *mut Self) -> *mut T { (*this).data }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn front(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> *mut T { (*this).data }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> *const T { (*this).data }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> *mut T { (*this).end }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn push_back_copy(this: *mut Self, value: *const T) {
        Self::ensure_one_more_capacity(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline]
    pub unsafe fn push_back_copy_2(this: *mut Self, value: *const T)
    where
        Self: MoveToNewStorage<T>,
        T: Ctor<*const T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::ensure_one_more_capacity_2(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at_ptr::<*const T>(this, v, value);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut T) { Self::emplace_back(this, value); }

    #[inline]
    pub unsafe fn push_back_2(this: *mut Self, value: *mut T)
    where
        Self: MoveToNewStorage<T>,
    {
        Self::emplace_back_move(this, value);
    }

    #[inline]
    pub unsafe fn push_back_3(this: *mut Self, value: *mut T)
    where
        Self: MoveToNewStorage<T>,
        T: Ctor<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::emplace_back_move_2(this, value);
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
    pub unsafe fn emplace_back_move(this: *mut Self, args: *mut T) -> *mut T
    where
        Self: MoveToNewStorage<T>,
    {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_3<U: Copy, V: Copy>(this: *mut Self, args: *mut U, args_2: *mut V) -> *mut T
    where
        T: NewWithKind<U, V>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <T as NewWithKind<U, V>>::new(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_move_2(this: *mut Self, args: *mut T) -> *mut T
    where
        Self: MoveToNewStorage<T>,
        T: Ctor<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        <T as Ctor<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(ptr, args);
        ptr
    }

    #[inline]
    pub unsafe fn insert_2(this: *mut Self, pos: *const T, first: *const T, last: *const T) -> *mut T {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion(this, pos, count, &raw mut assignable);
        mem_copy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<T>()));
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
    pub unsafe fn ensure_one_more_capacity_2(this: *mut Self)
    where
        Self: MoveToNewStorage<T>,
    {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_usize(this, Self::capacity(this).wrapping_add(1));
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
    pub unsafe fn copy_to_new_storage_src_2(this: *mut Self, dst: *mut T, src: *const T, src_end: *const T) {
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
    pub unsafe fn grow_usize(this: *mut Self, minimum: usize)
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
    pub unsafe fn emplace_at(this: *mut Self, target: *mut T, value: T) { rt::new_at(target, value); }

    #[inline]
    pub unsafe fn emplace_at_ptr<U: Copy>(this: *mut Self, target: *mut T, p1: U)
    where
        T: Ctor<U, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <T as Ctor<U, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(target, p1);
    }
}

impl ZoneVector<bool> {
    #[inline]
    pub unsafe fn with_size_bool(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<bool>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, false);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<*const CFunctionInfo> {
    #[inline]
    pub unsafe fn with_size_c_function_info(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<*const CFunctionInfo>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, ptr::null());
            p = p.add(1);
        }
        this
    }
}

impl IntVector {
    #[inline]
    pub unsafe fn with_size_i32(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<i32>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_i32(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, 0);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn crbegin(this: *const Self) -> reverse_iterator<*const i32> { make_reverse_iterator(Self::cend(this)) }

    #[inline]
    pub unsafe fn crend(this: *const Self) -> reverse_iterator<*const i32> { make_reverse_iterator(Self::cbegin(this)) }

    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *const i32) -> *mut i32 {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl<A0: Copy> ZoneVector<A0> {
    #[inline]
    pub unsafe fn with_size(size: usize, zone: *mut Zone) -> Self
    where
        A0: v8_maybe::New,
    {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<A0>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, <A0 as v8_maybe::New>::new());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_size_and_def_2(size: usize, def: *mut A0, zone: *mut Zone) -> Self
    where
        A0: Ctor<*const A0, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<A0>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at_ptr_2::<*const A0>(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_list_2(list: initializer_list<A0>, zone: *mut Zone) -> Self
    where
        Self: EmplaceAt<A0, *const A0>,
    {
        let mut this = Self { zone, data: ptr::null_mut(), end: ptr::null_mut(), capacity: ptr::null_mut() };
        let size = list.size();
        if size > 0 {
            this.data = Zone::allocate_array::<A0>(zone, size);
            Self::copy_to_new_storage_src(&raw mut this, this.data, list.begin(), list.end());
        } else {
            this.data = ptr::null_mut();
        }
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        this
    }

    #[inline]
    pub unsafe fn with_first_ptr(mut first: *mut A0, last: *mut A0, zone: *mut Zone) -> Self {
        let mut this = Self { zone, data: ptr::null_mut(), end: ptr::null_mut(), capacity: ptr::null_mut() };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 { Zone::allocate_array::<A0>(zone, size) } else { ptr::null_mut() };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        // DCHECK_EQ(first, last);
        this
    }

    #[inline]
    pub unsafe fn construct_move_zone_vector_move(this: *mut Self, other: *mut Self)
    where
        A0: Destroy,
    {
        (*this).zone = ptr::null_mut();
        (*this).data = ptr::null_mut();
        (*this).end = ptr::null_mut();
        (*this).capacity = ptr::null_mut();
        Self::assign_move_zone_vector_move(this, other);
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

    #[inline]
    pub unsafe fn assign_other_zone_vector(this: *mut Self, other: *const Self) -> *mut Self
    where
        A0: Destroy + Ctor<*const A0, 0, (), (), (), (), (), (), (), (), (), ()>,
        Self: EmplaceAt<A0, *const A0>,
    {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let mut dst = (*this).data;
            let mut p = (*this).data;
            while p < (*this).end {
                <A0 as Destroy>::destroy(p);
                p = p.add(1);
            }
            while src < (*other).end {
                Self::emplace_at_ptr_2::<*const A0>(this, dst, src);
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
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn assign_move_zone_vector_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        A0: Destroy,
    {
        // Self-assignment would cause undefined behavior, and is probably a bug.
        // DCHECK_NE(this, &other);
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone.is_null() {
            (*this).zone = (*other).zone;
            // DCHECK_EQ(zone, other.zone);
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
        (*other).capacity = ptr::null_mut();
        (*other).end = ptr::null_mut();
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
    pub unsafe fn resize(this: *mut Self, new_size: usize)
    where
        A0: v8_maybe::New,
    {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, <A0 as v8_maybe::New>::new());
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

    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const A0)
    where
        Self: CopyingOverwrite<A0> + EmplaceAt<A0, *const A0> + MoveToNewStorage<A0>,
        A0: Destroy + Ctor<*const A0, 0, (), (), (), (), (), (), (), (), (), ()>,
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
            Self::ensure_capacity_usize(this, new_size);
            let new_end = (*this).data.add(new_size);
            let mut p = (*this).data;
            while p < new_end {
                Self::emplace_at_ptr_2::<*const A0>(this, p, value);
                p = p.add(1);
            }
            (*this).end = new_end;
        }
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end = (*this).data; }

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
    pub unsafe fn reserve_usize(this: *mut Self, new_cap: usize)
    where
        Self: MoveToNewStorage<A0>,
        A0: Destroy,
    {
        Self::ensure_capacity_usize(this, new_cap);
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut A0 { (*this).data }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    // DCHECK_LT(pos, size());
    pub unsafe fn at(this: *const Self, pos: usize) -> *const A0 { (*this).data.add(pos) }

    #[inline]
    pub unsafe fn index(this: *const Self, pos: usize) -> *const A0 { Self::at(this, pos) }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn back_mut(this: *mut Self) -> *mut A0 { (*this).end.sub(1) }

    #[inline]
    // DCHECK_GT(end, data);
    pub unsafe fn back(this: *const Self) -> *const A0 { (*this).end.sub(1) }

    #[inline]
    pub unsafe fn rbegin_mut(this: *mut Self) -> reverse_iterator<*mut A0> {
        make_reverse_iterator(Self::end_mut(this))
    }

    #[inline]
    pub unsafe fn rend_mut(this: *mut Self) -> reverse_iterator<*mut A0> {
        make_reverse_iterator(Self::begin_mut(this))
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        // DCHECK_GT(end, data);
        (*this).end = (*this).end.sub(1);
    }

    #[inline]
    pub unsafe fn emplace_back_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: *mut T,
        args_2: *mut U,
        args_3: *mut V,
        args_4: *mut W,
    ) -> *mut A0
    where
        A0: NewWithSig<T, U, V, W>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <A0 as NewWithSig<T, U, V, W>>::new(*args, *args_2, *args_3, *args_4));
        ptr
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const A0, first: *mut A0, last: *mut A0) -> *mut A0
    where
        Self: MoveToNewStorage<A0> + MovingOverwrite<A0> + CopyingOverwrite<A0> + EmplaceAt<A0, *const A0>,
        A0: Destroy,
    {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_ptr(this, pos, count, &raw mut assignable);
        Self::copying_overwrite_with_src_end(this, position, first, first.add(assignable));
        Self::copy_to_new_storage_src(this, position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn insert_ptr(this: *mut Self, pos: *const A0, first: *mut A0, last: *mut A0) -> *mut A0 {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion(this, pos, count, &raw mut assignable);
        mem_copy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<A0>()));
        position
    }

    #[inline]
    pub unsafe fn insert_ptr_ptr(this: *mut Self, pos: *const A0, count: usize, value: *const A0) -> *mut A0 {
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
    pub unsafe fn insert_ptr_2(this: *mut Self, pos: *const A0, count: usize, value: *const A0) -> *mut A0
    where
        Self: MoveToNewStorage<A0> + MovingOverwrite<A0> + CopyingOverwrite<A0>,
        A0: Destroy + Ctor<*const A0, 0, (), (), (), (), (), (), (), (), (), ()>,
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
            Self::emplace_at_ptr_2::<*const A0>(this, dst, value);
            dst = dst.add(1);
        }
        position
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const A0) -> *mut A0
    where
        Self: Erase<A0>,
    {
        // DCHECK(data <= pos && pos <= end());
        if pos == Self::end_mut(this) as *const A0 {
            return pos as *mut A0;
        }
        <Self as Erase<A0>>::erase(this, pos, 1)
    }

    #[inline]
    pub unsafe fn erase_with_last(this: *mut Self, first: *const A0, last: *const A0) -> *mut A0
    where
        Self: Erase<A0>,
    {
        // DCHECK(data <= first && first <= last && last <= end());
        if first == last {
            return first as *mut A0;
        }
        <Self as Erase<A0>>::erase(this, first, rt::ptr_diff(last, first) as usize)
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_usize(this: *mut Self, minimum: usize)
    where
        Self: MoveToNewStorage<A0>,
        A0: Destroy,
    {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_usize_2(this, minimum);
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage(this: *mut Self, dst: *mut A0, src: *const A0)
    where
        Self: EmplaceAt<A0, *const A0>,
    {
        <Self as EmplaceAt<A0, *const A0>>::emplace_at(this, dst, src);
    }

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
        A0: OpAssign<*mut A0, (), (), ()>,
    {
        <A0 as OpAssign<*mut A0, (), (), ()>>::op_assign(dst, src);
    }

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
    pub unsafe fn grow_usize_2(this: *mut Self, minimum: usize)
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
    pub unsafe fn prepare_for_insertion(
        this: *mut Self,
        pos: *const A0,
        count: usize,
        assignable: *mut usize,
    ) -> *mut A0 {
        // DCHECK(data <= pos && pos <= end);
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end_mut(this), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<A0>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end(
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
                rt::memmove(
                    pos.add(count) as *mut rt::c_void,
                    pos as *const rt::c_void,
                    to_shift.wrapping_mul(size_of::<A0>()),
                );
            }
            (*this).end = (*this).end.add(count);
            return (*this).data.add(index);
        }
        (*this).data.add(index)
    }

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
        // DCHECK(data <= pos && pos <= end);
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end_mut(this), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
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
            // DCHECK_EQ(src > pos, to_shift > count);
            // DCHECK_IMPLIES(src > pos, dst == end);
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

    #[inline]
    pub unsafe fn erase_with_count_2(this: *mut Self, first: *const A0, count: usize) -> *mut A0
    where
        Self: MovingOverwrite<A0>,
        A0: Destroy,
    {
        // DCHECK(data <= first && first <= end());
        // DCHECK_LE(count, end() - first);
        let position = first as *mut A0;
        Self::moving_overwrite_with_src_end_2(this, position, position.add(count), Self::end_mut(this));
        let old_end = Self::end_mut(this);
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
        // DCHECK(data <= first && first <= end());
        // DCHECK_LE(count, end() - first);
        let position = first as *mut A0;
        Self::moving_overwrite_with_src_end(this, position, position.add(count), Self::end_mut(this));
        (*this).end = (*this).end.offset((count as isize).wrapping_neg());
        position
    }

    #[inline]
    pub unsafe fn emplace_at_ptr_2<T: Copy>(this: *mut Self, target: *mut A0, other: T)
    where
        A0: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <A0 as Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>>::ctor(target, other);
    }
}

impl ZoneVector<u8> {
    #[inline]
    pub unsafe fn with_size_u8(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<u8>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_u8(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, 0);
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<u32> {
    #[inline]
    pub unsafe fn with_size_u32(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<u32>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn with_size_usize_usize(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<usize>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }
}

impl<T: Copy> ZoneVector<*mut T> {
    #[inline]
    pub unsafe fn with_size_usize_zone(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<*mut T>(zone, size) } else { ptr::null_mut() },
            end: ptr::null_mut(),
            capacity: ptr::null_mut(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, ptr::null_mut());
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_usize(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, ptr::null_mut());
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<*const *mut T> {
        make_reverse_iterator(Self::end(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<*const *mut T> {
        make_reverse_iterator(Self::begin(this))
    }
}

impl ZoneVector<pair<Variable, OpIndex>> {
    #[inline]
    pub unsafe fn assign_other_variable(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let mut dst = (*this).data;
            while dst < (*this).end && src < (*other).end {
                let a = src as *const pair<Variable, OpIndex>;
                pair::assign(dst, a);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end {
                Self::emplace_at(this, dst, *src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end = dst;
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<pair<Variable, OpIndex>>((*this).zone, new_cap);
                Self::copy_to_new_storage_src_pair(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector<*mut LiveRange> {
    #[inline]
    pub unsafe fn assign_other_live_range(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let src = (*other).data;
        if Self::capacity(this) >= Self::size_live_range(other) && (*this).zone == (*other).zone {
            let dst = (*this).data;
            let size = Self::size_live_range(other);
            if size != 0 {
                mem_copy(
                    dst as *mut rt::c_void,
                    src as *const rt::c_void,
                    size.wrapping_mul(size_of::<*mut LiveRange>()),
                );
            }
            (*this).end = dst.add(size);
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<*mut LiveRange>((*this).zone, new_cap);
                Self::copy_to_new_storage_src_2(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size_live_range(other));
        }
        this
    }

    #[inline]
    pub unsafe fn size_live_range(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).data) as usize }

    #[inline]
    pub unsafe fn reserve_live_range(this: *mut Self, new_cap: usize) {
        Self::ensure_capacity_live_range(this, new_cap);
    }

    #[inline]
    pub unsafe fn push_back_copy_live_range(this: *mut Self, value: *const *mut LiveRange) {
        Self::ensure_one_more_capacity_live_range(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline]
    pub unsafe fn insert_ptr_live_range(
        this: *mut Self,
        pos: *const *mut LiveRange,
        count: usize,
        value: *const *mut LiveRange,
    ) -> *mut *mut LiveRange {
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_live_range(this, pos, count, &raw mut assignable);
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

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_live_range(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_live_range(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_live_range(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_live_range(this, minimum);
    }

    #[inline(never)]
    pub unsafe fn grow_live_range(this: *mut Self, minimum: usize) {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size_live_range(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<*mut LiveRange>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_live_range(
        this: *mut Self,
        pos: *const *mut LiveRange,
        count: usize,
        assignable: *mut usize,
    ) -> *mut *mut LiveRange {
        // DCHECK(data <= pos && pos <= end);
        check!(
            usize::MAX.wrapping_sub(Self::size_live_range(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end_mut(this), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
        if Self::capacity(this) < Self::size_live_range(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size_live_range(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<*mut LiveRange>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut *mut LiveRange,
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
                    to_shift.wrapping_mul(size_of::<*mut LiveRange>()),
                );
            }
            (*this).end = (*this).end.add(count);
            return (*this).data.add(index);
        }
        (*this).data.add(index)
    }
}

impl ZoneVector<*mut maglev_basic_block::BasicBlock> {
    #[inline]
    pub unsafe fn assign_other_basic_block(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let src = (*other).data;
        if Self::capacity(this) >= Self::size_basic_block(other) && (*this).zone == (*other).zone {
            let dst = (*this).data;
            let size = Self::size_basic_block(other);
            if size != 0 {
                mem_copy(
                    dst as *mut rt::c_void,
                    src as *const rt::c_void,
                    size.wrapping_mul(size_of::<*mut maglev_basic_block::BasicBlock>()),
                );
            }
            (*this).end = dst.add(size);
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<*mut maglev_basic_block::BasicBlock>((*this).zone, new_cap);
                Self::copy_to_new_storage_src_2(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size_basic_block(other));
        }
        this
    }

    #[inline]
    pub unsafe fn resize_basic_block(this: *mut Self, new_size: usize) {
        Self::ensure_capacity_basic_block(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, ptr::null_mut());
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn size_basic_block(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).data) as usize }

    #[inline]
    pub unsafe fn reserve_basic_block(this: *mut Self, new_cap: usize) {
        Self::ensure_capacity_basic_block(this, new_cap);
    }

    #[inline]
    pub unsafe fn push_back_copy_basic_block(this: *mut Self, value: *const *mut maglev_basic_block::BasicBlock) {
        Self::ensure_one_more_capacity_basic_block(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline]
    pub unsafe fn insert_basic_block(
        this: *mut Self,
        pos: *const *mut maglev_basic_block::BasicBlock,
        first: *mut *mut maglev_basic_block::BasicBlock,
        last: *mut *mut maglev_basic_block::BasicBlock,
    ) -> *mut *mut maglev_basic_block::BasicBlock {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_basic_block(this, pos, count, &raw mut assignable);
        mem_copy(
            position as *mut rt::c_void,
            first as *const rt::c_void,
            count.wrapping_mul(size_of::<*mut maglev_basic_block::BasicBlock>()),
        );
        position
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_basic_block(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_basic_block(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_basic_block(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_basic_block(this, minimum);
    }

    #[inline(never)]
    pub unsafe fn grow_basic_block(this: *mut Self, minimum: usize) {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size_basic_block(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<*mut maglev_basic_block::BasicBlock>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_basic_block(
        this: *mut Self,
        pos: *const *mut maglev_basic_block::BasicBlock,
        count: usize,
        assignable: *mut usize,
    ) -> *mut *mut maglev_basic_block::BasicBlock {
        // DCHECK(data <= pos && pos <= end);
        check!(
            usize::MAX.wrapping_sub(Self::size_basic_block(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end_mut(this), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
        if Self::capacity(this) < Self::size_basic_block(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size_basic_block(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<*mut maglev_basic_block::BasicBlock>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut *mut maglev_basic_block::BasicBlock,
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
                    to_shift.wrapping_mul(size_of::<*mut maglev_basic_block::BasicBlock>()),
                );
            }
            (*this).end = (*this).end.add(count);
            return (*this).data.add(index);
        }
        (*this).data.add(index)
    }
}

impl ZoneVector<LoopInfo> {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> Vector<LoopInfo> {
        let ret_ = vector_of(this);
        (*this).capacity = ptr::null_mut();
        (*this).end = ptr::null_mut();
        (*this).data = (*this).end;
        ret_
    }

    #[inline]
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut i32,
        args_4: *mut i32,
        args_5: *mut u16,
        args_6: *mut i32,
        args_7: *mut *mut Zone,
    ) -> *mut LoopInfo {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        LoopInfo::construct_with_register_count(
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
}

impl ZoneVector<pair<*mut Phi, Key>> {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        // DCHECK_EQ(zone, other.zone);
        swap_mut(&raw mut (*this).data, &raw mut (*other).data);
        swap_mut(&raw mut (*this).end, &raw mut (*other).end);
        swap_mut(&raw mut (*this).capacity, &raw mut (*other).capacity);
    }
}

impl<T: Copy> ZoneVector<*const T> {
    #[inline]
    pub unsafe fn resize_usize(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, ptr::null());
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<SourcePosition> {
    #[inline]
    pub unsafe fn resize_source_position(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED));
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<PushParameter> {
    #[inline]
    pub unsafe fn resize_push_parameter(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(
                this,
                p,
                PushParameter::new(OpIndex::new(), LinkageLocation::for_any_register(MachineType::None_())),
            );
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<Type> {
    #[inline]
    pub unsafe fn resize_type(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at_type(this, p);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn emplace_at_type(this: *mut Self, target: *mut Type) { Type::construct(target); }
}

impl ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> {
    #[inline]
    pub unsafe fn resize_with_value_loop_info(
        this: *mut Self,
        new_size: usize,
        value: *const TurboshaftSpecialRPONumbererLoopInfo,
    ) {
        Self::ensure_capacity_usize(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at_ptr(this, p, value);
            p = p.add(1);
        }
        let mut p = new_end;
        while p < (*this).end {
            TurboshaftSpecialRPONumbererLoopInfo::destroy(p);
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<pair<i32, i32>> {
    #[inline]
    pub unsafe fn assign_i32(this: *mut Self, new_size: usize, value: *const pair<i32, i32>) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data.add(new_size);
            let assignable = (*this).data.add(Self::size(this).min(new_size));
            let mut p = (*this).data;
            while p < assignable {
                Self::copying_overwrite_pair(this, p, value);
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
            Self::ensure_capacity_usize_2(this, new_size);
            let new_end = (*this).data.add(new_size);
            let mut p = (*this).data;
            while p < new_end {
                Self::emplace_at(this, p, *value);
                p = p.add(1);
            }
            (*this).end = new_end;
        }
    }
}

impl ZoneVector<*mut ScheduleGraphNode> {
    #[inline]
    pub unsafe fn size_schedule_graph_node(this: *const Self) -> usize {
        rt::ptr_diff((*this).end, (*this).data) as usize
    }

    #[inline]
    pub unsafe fn push_back_copy_schedule_graph_node(this: *mut Self, value: *const *mut ScheduleGraphNode) {
        Self::ensure_one_more_capacity_schedule_graph_node(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_schedule_graph_node(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_schedule_graph_node(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(never)]
    pub unsafe fn grow_schedule_graph_node(this: *mut Self, minimum: usize) {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size_schedule_graph_node(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<*mut ScheduleGraphNode>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }
}

impl ZoneVector<ExitEdge> {
    #[inline]
    pub unsafe fn size_exit_edge(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).data) as usize }

    #[inline]
    pub unsafe fn push_back_copy_exit_edge(this: *mut Self, value: *const ExitEdge) {
        Self::ensure_one_more_capacity_exit_edge(this);
        let v = (*this).end;
        (*this).end = v.add(1);
        Self::emplace_at(this, v, *value);
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_exit_edge(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_exit_edge(this, Self::capacity(this).wrapping_add(1));
    }

    #[inline(never)]
    pub unsafe fn grow_exit_edge(this: *mut Self, minimum: usize) {
        let old_data = (*this).data;
        let old_end = (*this).end;
        let old_size = Self::size_exit_edge(this);
        let new_capacity = Self::new_capacity(this, minimum);
        (*this).data = Zone::allocate_array::<ExitEdge>((*this).zone, new_capacity);
        (*this).end = (*this).data.add(old_size);
        if !old_data.is_null() {
            Self::move_to_new_storage_with_src_end(this, (*this).data, old_data, old_end);
        }
        (*this).capacity = (*this).data.add(new_capacity);
    }
}

impl<T: Copy, U: Copy> ZoneVector<pair<T, U>> {
    #[inline]
    pub unsafe fn reserve_usize_2(this: *mut Self, new_cap: usize) { Self::ensure_capacity_usize_2(this, new_cap); }

    #[inline]
    pub unsafe fn emplace_back_ptr_ref(this: *mut Self, args: *mut T, args_2: *mut U) -> *mut pair<T, U> {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::with_u1(*args, *args_2));
        ptr
    }

    #[inline(always)]
    pub unsafe fn ensure_capacity_usize_2(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::grow_usize(this, minimum);
    }
}

impl ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> {
    #[inline]
    pub unsafe fn pop_back_special_rpo_stack_frame(this: *mut Self) {
        // DCHECK_GT(end, data);
        (*this).end = (*this).end.sub(1);
        TurboshaftSpecialRPONumbererSpecialRPOStackFrame::destroy((*this).end);
    }

    #[inline]
    pub unsafe fn emplace_back_special_rpo_stack_frame(
        this: *mut Self,
        args: *mut *const Block,
        args_2: *mut i32,
        args_3: *mut SmallVector<*mut Block, 4>,
    ) -> *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
        Self::ensure_one_more_capacity_special_rpo_stack_frame(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        {
            rt::temp!(t, SmallVector<*mut Block, 4>);
            TurboshaftSpecialRPONumbererSpecialRPOStackFrame::construct(ptr, *args, *args_2 as usize, {
                SmallVector::construct_move::<{ INLINE_SIZE_4 }, 32>(t.p(), args_3);
                t.live()
            });
        }
        ptr
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_special_rpo_stack_frame(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_usize_2(this, Self::capacity(this).wrapping_add(1));
    }
}

impl ZoneVector<pair<*const Operation, DemandedBytes>> {
    #[inline]
    pub unsafe fn emplace_back_demanded_bytes(
        this: *mut Self,
        args: *mut *const Simd128ShuffleOp,
        args_2: *mut DemandedBytes,
    ) -> *mut pair<*const Operation, DemandedBytes> {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::with_u1_demanded_bytes(*args, *args_2));
        ptr
    }
}

impl ZoneVector<pair<OpIndex, OpIndex>> {
    #[inline]
    pub unsafe fn emplace_back_op_index(
        this: *mut Self,
        args: *mut V<Any>,
        args_2: *mut OpIndex,
    ) -> *mut pair<OpIndex, OpIndex> {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::<OpIndex, OpIndex>::with_u1_7(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn insert_op_index(
        this: *mut Self,
        pos: *const pair<OpIndex, OpIndex>,
        first: *mut pair<OpIndex, OpIndex>,
        last: *mut pair<OpIndex, OpIndex>,
    ) -> *mut pair<OpIndex, OpIndex> {
        // DCHECK_LE(0, last - first);
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_op_index(this, pos, count, &raw mut assignable);
        Self::copying_overwrite_with_src_end(this, position, first, first.add(assignable));
        Self::copy_to_new_storage_src_pair(this, position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_op_index(
        this: *mut Self,
        pos: *const pair<OpIndex, OpIndex>,
        count: usize,
        assignable: *mut usize,
    ) -> *mut pair<OpIndex, OpIndex> {
        // DCHECK(data <= pos && pos <= end);
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end_mut(this), pos) as usize;
        // DCHECK_EQ(index + to_shift, size());
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<pair<OpIndex, OpIndex>>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end_ptr(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end_ptr(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut pair<OpIndex, OpIndex>,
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
                Self::move_to_new_storage_2(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            // DCHECK_EQ(src > pos, to_shift > count);
            // DCHECK_IMPLIES(src > pos, dst == end);
            while src as *const pair<OpIndex, OpIndex> > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::moving_overwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end = (*this).end.add(count);
        }
        (*this).data.add(index)
    }
}

impl ZoneVector<pair<ModuleTypeIndex, u32>> {
    #[inline]
    pub unsafe fn emplace_back_module_type_index(
        this: *mut Self,
        args: *mut ModuleTypeIndex,
        args_2: *mut i32,
    ) -> *mut pair<ModuleTypeIndex, u32> {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::with_u1_3(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ConditionalChainEntry> {
    #[inline]
    pub unsafe fn emplace_back_conditional_chain_entry(
        this: *mut Self,
        args: *mut *mut Expression,
        args_2: *mut *mut Expression,
        args_3: *mut i32,
    ) -> *mut ConditionalChainEntry {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, ConditionalChainEntry::new(*args, *args_2, *args_3));
        ptr
    }
}

impl ZoneVector<FrameTranslationBuilderInstruction> {
    #[inline]
    pub unsafe fn emplace_back_signed_operand(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut SignedOperand,
        args_5: *mut UnsignedOperand,
        args_6: *mut SignedOperand,
        args_7: *mut SignedOperand,
    ) -> *mut FrameTranslationBuilderInstruction {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilderInstruction::new_signed_operand_signed_operand(
                *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7,
            ),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_frame_translation_builder_instruction(
        this: *mut Self,
        args: *mut TranslationOpcode,
    ) -> *mut FrameTranslationBuilderInstruction {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilderInstruction::new(*args));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref_signed_operand<T: Copy, U: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut T,
        args_5: *mut U,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: NewWith3Operands<T, U>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(
            ptr,
            <FrameTranslationBuilderInstruction as NewWith3Operands<T, U>>::new(
                *args, *args_2, *args_3, *args_4, *args_5,
            ),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_unsigned_operand<T: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut T,
        args_4: *mut UnsignedOperand,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: NewWith2Operands<T>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(
            ptr,
            <FrameTranslationBuilderInstruction as NewWith2Operands<T>>::new(*args, *args_2, *args_3, *args_4),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_translation_opcode<T: Copy, U: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut T,
        args_3: *mut U,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: NewWithOperands<T, U>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <FrameTranslationBuilderInstruction as NewWithOperands<T, U>>::new(*args, *args_2, *args_3));
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_ref_ref<T: Copy>(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut T,
    ) -> *mut FrameTranslationBuilderInstruction
    where
        FrameTranslationBuilderInstruction: New<T>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <FrameTranslationBuilderInstruction as New<T>>::new(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ZoneVector<bool>> {
    #[inline]
    pub unsafe fn emplace_back_bool(this: *mut Self, args: *mut i32, args_2: *mut *mut Zone) -> *mut ZoneVector<bool> {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<bool>::with_size_bool(*args as usize, *args_2));
        ptr
    }
}

impl ZoneVector<ZoneVector<OpIndex>> {
    #[inline]
    pub unsafe fn emplace_back_zone(this: *mut Self, args: *mut *mut Zone) -> *mut ZoneVector<OpIndex> {
        Self::ensure_one_more_capacity_2(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<OpIndex>::new(*args));
        ptr
    }
}

impl ZoneVector<EffectHandlerInfo> {
    #[inline]
    pub unsafe fn emplace_back_canonical_type_index(
        this: *mut Self,
        args: *mut EffectHandlerTagIndex,
        args_2: *mut *mut rt::c_void,
        args_3: *mut i32,
        args_4: *mut CanonicalTypeIndex,
    ) -> *mut EffectHandlerInfo {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, EffectHandlerInfo::new(*args, ptr::null_mut(), *args_3, *args_4));
        ptr
    }
}

impl ZoneVector<MultiUserBits> {
    #[inline]
    pub unsafe fn emplace_back_multi_user_bits(
        this: *mut Self,
        args: *mut *const Operation,
        args_2: *mut DemandState,
        args_3: *mut i32,
    ) -> *mut MultiUserBits {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, MultiUserBits::new(*args, *args_2, *args_3 as u32));
        ptr
    }
}

impl ZoneVector<BlockPatch> {
    #[inline]
    pub unsafe fn emplace_back_isize(
        this: *mut Self,
        args: *mut isize,
        args_2: *mut *mut maglev_ir::Node,
    ) -> *mut BlockPatch {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(BlockPatch);
            v.diff = *args;
            v.new_node = *args_2;
            v
        });
        ptr
    }
}

impl ZoneVector<TypeDefinition> {
    #[inline]
    pub unsafe fn emplace_back_shared_flag<T: Copy>(
        this: *mut Self,
        args: *mut *mut T,
        args_2: *mut ModuleTypeIndex,
        args_3: *mut bool,
        args_4: *mut SharedFlag,
    ) -> *mut TypeDefinition
    where
        TypeDefinition: NewWithType<T>,
    {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, <TypeDefinition as NewWithType<T>>::new(*args, *args_2, *args_3, *args_4));
        ptr
    }
}

impl ZoneVector<WasmCodeRange> {
    #[inline]
    pub unsafe fn emplace_back_u32(this: *mut Self, args: *mut u32, args_2: *mut u32) -> *mut WasmCodeRange {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, WasmCodeRange::with_start(*args as i32, *args_2 as i32));
        ptr
    }
}

impl ZoneVector<WasmModuleBuilderRecGroup> {
    #[inline]
    pub unsafe fn emplace_back_u32(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilderRecGroup {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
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
    pub unsafe fn emplace_back_entry_kind(
        this: *mut Self,
        args: *mut WasmElemSegmentEntryKind,
        args_2: *mut i32,
    ) -> *mut WasmElemSegmentEntry {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, WasmElemSegmentEntry::new(*args, *args_2 as u32));
        ptr
    }
}

impl NodeVector {
    #[inline]
    pub unsafe fn insert_const_iterator(
        this: *mut Self,
        pos: *const *mut Node,
        mut first: UsesConstIterator,
        last: UsesConstIterator,
    ) -> *mut *mut Node {
        let position: *mut *mut Node;
        if pos == Self::end_mut(this) as *const *mut Node {
            position = (*this).end;
            while first.ne(last) {
                Self::ensure_one_more_capacity(this);
                let v = (*this).end;
                (*this).end = v.add(1);
                Self::emplace_at(this, v, UsesConstIterator::post_inc(&raw mut first, 0).deref());
            }
        } else {
            unimplemented!();
        }
        position
    }
}

pub const MIN_CAPACITY: usize = 2;

impl<T: Copy> ZoneVector<pair<T, T>> {
    #[inline(always)]
    pub unsafe fn copying_overwrite_pair(this: *mut Self, dst: *mut pair<T, T>, src: *const pair<T, T>) {
        pair::assign(dst, src);
    }
}

impl<T: Copy> ZoneVector<pair<T, OpIndex>> {
    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_pair(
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

impl<A0: Copy> rt::Destroy for ZoneVector<A0>
where
    A0: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector<A0>) { ZoneVector::<A0>::destroy(this) }
}

impl<T: Copy> NewWithZone<*mut Zone, (), false, (), (), false> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { ZoneVector::<T>::new(zone) }
}

impl<T: Copy> compiler::New<initializer_list<T>, *mut Zone> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn new(list: initializer_list<T>, zone: *mut Zone) -> Self { ZoneVector::<T>::with_list(list, zone) }
}

pub trait Assign: Sized {
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self;
}

impl<T: Copy> Ctor<*const ZoneVector<T>, 0, (), (), (), (), (), (), (), (), (), ()> for ZoneVector<T>
where
    Self: Assign,
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *const Self) { ZoneVector::<T>::construct_copy(this, other) }
}

impl<T: Copy> Ctor<*mut ZoneVector<T>, 0, (), (), (), (), (), (), (), (), (), ()> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) { ZoneVector::<T>::construct_move(this, other) }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<A0: Copy> Dtor<(), (), (), 0, 0, 0> for ZoneVector<A0>
where
    A0: Destroy,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ZoneVector::<A0>::destroy(this) }
}

pub trait EmplaceAt<T, U>: Sized {
    unsafe fn emplace_at(this: *mut Self, target: *mut T, p1: U);
}

rt::forward!(ZoneVector<*const CompilationDependency> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<u8> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<MapRef> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(NodeVector as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<OptionalObjectRef> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<*mut TopLevelLiveRange> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<*mut Block> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<ElidedStringPart> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<*mut maglev_ir::Node> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other);
rt::forward!(ZoneVector<pair<Variable, OpIndex>> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_variable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_copy_assignable);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_zone_vector);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_zone_vector);
rt::forward!(ZoneVector<ZoneVector<MapRef>> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_zone_vector_2);
rt::forward!(ZoneVector<PropertyAccessInfo> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_zone_vector_2);
rt::forward!(ZoneVector<*mut LiveRange> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_live_range);
rt::forward!(ZoneVector<*mut maglev_basic_block::BasicBlock> as Assign: assign(this: *mut Self, other: *const Self) -> *mut Self = Self::assign_other_basic_block);

impl<T: Copy> AssignMoveWithOther for ZoneVector<T> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self { ZoneVector::<T>::assign_move(this, other) }
}

impl<T: Copy> Resize for ZoneVector<*const T> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<*const T>::resize_usize(this, new_size) }
}

rt::forward!(IntVector as Resize: resize(this: *mut Self, new_size: usize) = Self::resize_i32);

impl<T: Copy> Resize for ZoneVector<optional<T>> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { ZoneVector::<optional<T>>::resize(this, new_size) }
}

rt::forward!(ZoneVector<Handle<Object>> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(InstructionOperandVector as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<RepresentationSelectorNodeInfo> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<RpoNumber> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<PerNodeData> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<BlockIndex> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<MaybeRegisterRepresentation> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<OpIndex> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<MaybeSnapshot<*const ValueNode>> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<V<Any>> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<BytecodeLabel> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize);
rt::forward!(ZoneVector<SourcePosition> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize_source_position);
rt::forward!(ZoneVector<Type> as Resize: resize(this: *mut Self, new_size: usize) = Self::resize_type);

pub trait CopyingOverwrite<A0>: Sized {
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut A0, src: *const A0);
}

impl<T: Copy> Size for ZoneVector<T> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { ZoneVector::<T>::size(this) }
}

impl<T: Copy> Empty for ZoneVector<T> {
    #[inline(always)]
    unsafe fn empty(this: *const Self) -> bool { ZoneVector::<T>::empty(this) }
}

impl<A0: Copy> Data<*mut ZoneVector<A0>, *mut A0> for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut A0 { ZoneVector::<A0>::data_mut(this) }
}

impl<T: Copy> Data<*const ZoneVector<T>, *const T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const T { ZoneVector::<T>::data(this) }
}

impl<T: Copy> Front<T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn front(this: *const Self) -> *const T { ZoneVector::<T>::front(this) }
}

impl<T: Copy> Begin<*mut ZoneVector<T>, *mut T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> *mut T { ZoneVector::<T>::begin_mut(this) }
}

impl<T: Copy> Begin<*const ZoneVector<T>, *const T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *const T { ZoneVector::<T>::begin(this) }
}

impl<T: Copy> End<*mut ZoneVector<T>, *mut T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> *mut T { ZoneVector::<T>::end_mut(this) }
}

impl<T: Copy> End<*const ZoneVector<T>, *const T> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { ZoneVector::<T>::end(this) }
}

impl<A0: Copy> Rbegin_3<*mut A0> for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut A0> { ZoneVector::<A0>::rbegin_mut(this) }
}

impl<T: Copy> Rbegin<*const *mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<*const *mut T> { ZoneVector::<*mut T>::rbegin(this) }
}

impl<A0: Copy> Rend_3<*mut A0> for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut A0> { ZoneVector::<A0>::rend_mut(this) }
}

impl<T: Copy> Rend<*const *mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<*const *mut T> { ZoneVector::<*mut T>::rend(this) }
}

impl<T: Copy> PushBack<*mut T, 0> for ZoneVector<T> {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, value: *mut T) { ZoneVector::<T>::push_back(this, value) }
}

impl<A0: Copy> PopBack for ZoneVector<A0> {
    #[inline(always)]
    unsafe fn pop_back(this: *mut Self) { ZoneVector::<A0>::pop_back(this) }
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

pub trait NewWithType<T>: Sized {
    unsafe fn new(type_: *const T, supertype: ModuleTypeIndex, is_final: bool, is_shared: SharedFlag)
    -> TypeDefinition;
}

pub trait Erase<A0>: Sized {
    unsafe fn erase(this: *mut Self, first: *const A0, count: usize) -> *mut A0;
}

impl<T: Copy, U: Copy> MoveToNewStorage<pair<T, U>> for ZoneVector<pair<T, U>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut pair<T, U>, src: *mut pair<T, U>) {
        ZoneVector::<pair<T, U>>::move_to_new_storage_2(this, dst, src)
    }
}

rt::forward!(DeoptimizationVector as MoveToNewStorage<DeoptimizationEntry>: move_to_new_storage(this: *mut Self, dst: *mut DeoptimizationEntry, src: *mut DeoptimizationEntry) = Self::move_to_new_storage_2);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as MoveToNewStorage<CopyAssignable>: move_to_new_storage(this: *mut Self, dst: *mut CopyAssignable, src: *mut CopyAssignable) = Self::move_to_new_storage_3);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as MoveToNewStorage<NotAssignable>: move_to_new_storage(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) = Self::move_to_new_storage_3);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as MoveToNewStorage<MoveAssignable>: move_to_new_storage(this: *mut Self, dst: *mut MoveAssignable, src: *mut MoveAssignable) = Self::move_to_new_storage);

impl<T: Copy> MoveToNewStorage<ZoneVector<T>> for ZoneVector<ZoneVector<T>> {
    #[inline(always)]
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut ZoneVector<T>, src: *mut ZoneVector<T>) {
        ZoneVector::<ZoneVector<T>>::move_to_new_storage(this, dst, src)
    }
}

rt::forward!(ZoneVector<ElementAccessInfo> as MoveToNewStorage<ElementAccessInfo>: move_to_new_storage(this: *mut Self, dst: *mut ElementAccessInfo, src: *mut ElementAccessInfo) = Self::move_to_new_storage);
rt::forward!(ZoneVector<LoopInfo> as MoveToNewStorage<LoopInfo>: move_to_new_storage(this: *mut Self, dst: *mut LoopInfo, src: *mut LoopInfo) = Self::move_to_new_storage);
rt::forward!(ZoneVector<LoopTreeLoop> as MoveToNewStorage<LoopTreeLoop>: move_to_new_storage(this: *mut Self, dst: *mut LoopTreeLoop, src: *mut LoopTreeLoop) = Self::move_to_new_storage);
rt::forward!(ZoneVector<PropertyAccessInfo> as MoveToNewStorage<PropertyAccessInfo>: move_to_new_storage(this: *mut Self, dst: *mut PropertyAccessInfo, src: *mut PropertyAccessInfo) = Self::move_to_new_storage);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> as MoveToNewStorage<TurboshaftSpecialRPONumbererLoopInfo>: move_to_new_storage(this: *mut Self, dst: *mut TurboshaftSpecialRPONumbererLoopInfo, src: *mut TurboshaftSpecialRPONumbererLoopInfo) = Self::move_to_new_storage);
rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> as MoveToNewStorage<TurboshaftSpecialRPONumbererSpecialRPOStackFrame>: move_to_new_storage(this: *mut Self, dst: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame, src: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame) = Self::move_to_new_storage);
rt::forward!(ZoneVector<WasmModuleBuilderWasmDataSegment> as MoveToNewStorage<WasmModuleBuilderWasmDataSegment>: move_to_new_storage(this: *mut Self, dst: *mut WasmModuleBuilderWasmDataSegment, src: *mut WasmModuleBuilderWasmDataSegment) = Self::move_to_new_storage);
rt::forward!(ZoneVector<WasmModuleBuilderWasmElemSegment> as MoveToNewStorage<WasmModuleBuilderWasmElemSegment>: move_to_new_storage(this: *mut Self, dst: *mut WasmModuleBuilderWasmElemSegment, src: *mut WasmModuleBuilderWasmElemSegment) = Self::move_to_new_storage);
rt::forward!(ZoneVector<bool> as CopyingOverwrite<bool>: copying_overwrite(this: *mut Self, dst: *mut bool, src: *const bool) = Self::copying_overwrite);
rt::forward!(IntVector as CopyingOverwrite<i32>: copying_overwrite(this: *mut Self, dst: *mut i32, src: *const i32) = Self::copying_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as CopyingOverwrite<CopyAssignable>: copying_overwrite(this: *mut Self, dst: *mut CopyAssignable, src: *const CopyAssignable) = Self::copying_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as CopyingOverwrite<Trivial>: copying_overwrite(this: *mut Self, dst: *mut Trivial, src: *const Trivial) = Self::copying_overwrite);

impl<T: Copy> CopyingOverwrite<*mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut *mut T, src: *const *mut T) {
        ZoneVector::<*mut T>::copying_overwrite(this, dst, src)
    }
}

rt::forward!(ZoneVector<RpoNumber> as CopyingOverwrite<RpoNumber>: copying_overwrite(this: *mut Self, dst: *mut RpoNumber, src: *const RpoNumber) = Self::copying_overwrite);
rt::forward!(ZoneVector<StateValueDescriptor> as CopyingOverwrite<StateValueDescriptor>: copying_overwrite(this: *mut Self, dst: *mut StateValueDescriptor, src: *const StateValueDescriptor) = Self::copying_overwrite);
rt::forward!(ZoneVector<TurbolizerInstructionStartInfo> as CopyingOverwrite<TurbolizerInstructionStartInfo>: copying_overwrite(this: *mut Self, dst: *mut TurbolizerInstructionStartInfo, src: *const TurbolizerInstructionStartInfo) = Self::copying_overwrite);
rt::forward!(ZoneVector<UseInterval> as CopyingOverwrite<UseInterval>: copying_overwrite(this: *mut Self, dst: *mut UseInterval, src: *const UseInterval) = Self::copying_overwrite);
rt::forward!(ZoneVector<MapMaskAndOr> as CopyingOverwrite<MapMaskAndOr>: copying_overwrite(this: *mut Self, dst: *mut MapMaskAndOr, src: *const MapMaskAndOr) = Self::copying_overwrite);
rt::forward!(ZoneVector<OpIndex> as CopyingOverwrite<OpIndex>: copying_overwrite(this: *mut Self, dst: *mut OpIndex, src: *const OpIndex) = Self::copying_overwrite);
rt::forward!(ZoneVector<StoreObservability> as CopyingOverwrite<StoreObservability>: copying_overwrite(this: *mut Self, dst: *mut StoreObservability, src: *const StoreObservability) = Self::copying_overwrite);
rt::forward!(ZoneVector<Type> as CopyingOverwrite<Type>: copying_overwrite(this: *mut Self, dst: *mut Type, src: *const Type) = Self::copying_overwrite);
rt::forward!(ZoneVector<ValueType> as CopyingOverwrite<ValueType>: copying_overwrite(this: *mut Self, dst: *mut ValueType, src: *const ValueType) = Self::copying_overwrite);

impl<T: Copy> CopyingOverwrite<pair<T, T>> for ZoneVector<pair<T, T>> {
    #[inline(always)]
    unsafe fn copying_overwrite(this: *mut Self, dst: *mut pair<T, T>, src: *const pair<T, T>) {
        ZoneVector::<pair<T, T>>::copying_overwrite_pair(this, dst, src)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as CopyingOverwrite<MoveAssignable>: copying_overwrite(this: *mut Self, dst: *mut MoveAssignable, src: *const MoveAssignable) = Self::copying_overwrite_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as CopyingOverwrite<NotAssignable>: copying_overwrite(this: *mut Self, dst: *mut NotAssignable, src: *const NotAssignable) = Self::copying_overwrite_ptr);
rt::forward!(ZoneVector<pair<OpIndex, OpIndex>> as MovingOverwrite<pair<OpIndex, OpIndex>>: moving_overwrite(this: *mut Self, dst: *mut pair<OpIndex, OpIndex>, src: *mut pair<OpIndex, OpIndex>) = Self::moving_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as MovingOverwrite<MoveAssignable>: moving_overwrite(this: *mut Self, dst: *mut MoveAssignable, src: *mut MoveAssignable) = Self::moving_overwrite);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as MovingOverwrite<CopyAssignable>: moving_overwrite(this: *mut Self, dst: *mut CopyAssignable, src: *mut CopyAssignable) = Self::moving_overwrite_2);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as MovingOverwrite<NotAssignable>: moving_overwrite(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) = Self::moving_overwrite_2);

pub trait MoveToNewStorage<T>: Sized {
    unsafe fn move_to_new_storage(this: *mut Self, dst: *mut T, src: *mut T);
}

pub trait MovingOverwrite<A0>: Sized {
    unsafe fn moving_overwrite(this: *mut Self, dst: *mut A0, src: *mut A0);
}

#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as Erase<CopyAssignable>: erase(this: *mut Self, first: *const CopyAssignable, count: usize) -> *mut CopyAssignable = Self::erase_with_count_2);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<MoveAssignable> as Erase<MoveAssignable>: erase(this: *mut Self, first: *const MoveAssignable, count: usize) -> *mut MoveAssignable = Self::erase_with_count_2);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as Erase<NotAssignable>: erase(this: *mut Self, first: *const NotAssignable, count: usize) -> *mut NotAssignable = Self::erase_with_count_2);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<Trivial> as Erase<Trivial>: erase(this: *mut Self, first: *const Trivial, count: usize) -> *mut Trivial = Self::erase_with_count);

impl<T: Copy> Erase<*mut T> for ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn erase(this: *mut Self, first: *const *mut T, count: usize) -> *mut *mut T {
        ZoneVector::<*mut T>::erase_with_count(this, first, count)
    }
}

rt::forward!(ZoneVector<MapRef> as Erase<MapRef>: erase(this: *mut Self, first: *const MapRef, count: usize) -> *mut MapRef = Self::erase_with_count);
#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<CopyAssignable> as EmplaceAt<CopyAssignable, *const CopyAssignable>: emplace_at(this: *mut Self, target: *mut CopyAssignable, other: *const CopyAssignable) = Self::emplace_at_ptr_2::<*const CopyAssignable>);

#[cfg(feature = "unittests")]
impl<T: Copy> EmplaceAt<MoveAssignable, T> for ZoneVector<MoveAssignable>
where
    MoveAssignable: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut MoveAssignable, other: T) {
        ZoneVector::<MoveAssignable>::emplace_at_ptr_2::<T>(this, target, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ZoneVector<NotAssignable> as EmplaceAt<NotAssignable, *const NotAssignable>: emplace_at(this: *mut Self, target: *mut NotAssignable, other: *const NotAssignable) = Self::emplace_at_ptr_2::<*const NotAssignable>);

impl<T: Copy, U: Copy> EmplaceAt<ZoneVector<T>, U> for ZoneVector<ZoneVector<T>>
where
    ZoneVector<T>: Ctor<U, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut ZoneVector<T>, other: U) {
        ZoneVector::<ZoneVector<T>>::emplace_at_ptr_2::<U>(this, target, other)
    }
}

impl<T: Copy> EmplaceAt<ElementAccessInfo, T> for ZoneVector<ElementAccessInfo>
where
    ElementAccessInfo: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut ElementAccessInfo, p1: T) {
        ZoneVector::<ElementAccessInfo>::emplace_at_ptr::<T>(this, target, p1)
    }
}

rt::forward!(ZoneVector<LoopInfo> as EmplaceAt<LoopInfo, *mut LoopInfo>: emplace_at(this: *mut Self, target: *mut LoopInfo, p1: *mut LoopInfo) = Self::emplace_at_ptr::<*mut LoopInfo>);
rt::forward!(ZoneVector<LoopTreeLoop> as EmplaceAt<LoopTreeLoop, *mut LoopTreeLoop>: emplace_at(this: *mut Self, target: *mut LoopTreeLoop, p1: *mut LoopTreeLoop) = Self::emplace_at_ptr::<*mut LoopTreeLoop>);

impl<T: Copy> EmplaceAt<PropertyAccessInfo, T> for ZoneVector<PropertyAccessInfo>
where
    PropertyAccessInfo: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut PropertyAccessInfo, p1: T) {
        ZoneVector::<PropertyAccessInfo>::emplace_at_ptr::<T>(this, target, p1)
    }
}

impl<T: Copy> EmplaceAt<TurboshaftSpecialRPONumbererLoopInfo, T> for ZoneVector<TurboshaftSpecialRPONumbererLoopInfo>
where
    TurboshaftSpecialRPONumbererLoopInfo: Ctor<T, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn emplace_at(this: *mut Self, target: *mut TurboshaftSpecialRPONumbererLoopInfo, p1: T) {
        ZoneVector::<TurboshaftSpecialRPONumbererLoopInfo>::emplace_at_ptr::<T>(this, target, p1)
    }
}

rt::forward!(ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> as EmplaceAt<TurboshaftSpecialRPONumbererSpecialRPOStackFrame, *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame>: emplace_at(this: *mut Self, target: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame, p1: *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame) = Self::emplace_at_ptr::<*mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame>);
rt::forward!(ZoneVector<WasmModuleBuilderWasmDataSegment> as EmplaceAt<WasmModuleBuilderWasmDataSegment, *mut WasmModuleBuilderWasmDataSegment>: emplace_at(this: *mut Self, target: *mut WasmModuleBuilderWasmDataSegment, p1: *mut WasmModuleBuilderWasmDataSegment) = Self::emplace_at_ptr::<*mut WasmModuleBuilderWasmDataSegment>);
rt::forward!(ZoneVector<WasmModuleBuilderWasmElemSegment> as EmplaceAt<WasmModuleBuilderWasmElemSegment, *mut WasmModuleBuilderWasmElemSegment>: emplace_at(this: *mut Self, target: *mut WasmModuleBuilderWasmElemSegment, p1: *mut WasmModuleBuilderWasmElemSegment) = Self::emplace_at_ptr::<*mut WasmModuleBuilderWasmElemSegment>);

pub unsafe fn eq(lhs: *const ZoneVector<u16>, rhs: *const ZoneVector<u16>) -> bool {
    equal_with_last2(ZoneVector::begin(lhs), ZoneVector::end(lhs), ZoneVector::begin(rhs), ZoneVector::end(rhs))
}

pub unsafe fn lt(lhs: *const ZoneVector<u16>, rhs: *const ZoneVector<u16>) -> bool {
    lexicographical_compare(ZoneVector::begin(lhs), ZoneVector::end(lhs), ZoneVector::begin(rhs), ZoneVector::end(rhs))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet<T, GetIntrusiveSetIndex> {
    pub base: IntrusiveSet<T, GetIntrusiveSetIndex>,
}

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
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, index_functor: GetIntrusiveSetIndex) {
        IntrusiveSet::construct(
            this as *mut IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>,
            &mut ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::new(zone),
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

impl<T: Copy> ZoneDeque<T> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self { base: rt::room::<DequeRecyclingZoneAllocator<T>>() };
        DequeRecyclingZoneAllocator::construct_move(
            &raw mut this as *mut DequeRecyclingZoneAllocator<T>,
            other as *mut DequeRecyclingZoneAllocator<T>,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        DequeRecyclingZoneAllocator::destroy::<N, M>(this as *mut DequeRecyclingZoneAllocator<T>);
    }

    /// Constructs an empty deque.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room::<DequeRecyclingZoneAllocator<T>>() };
        DequeRecyclingZoneAllocator::construct(
            &raw mut this as *mut DequeRecyclingZoneAllocator<T>,
            RecyclingZoneAllocator::<T>::new(zone),
        );
        this
    }
}

pub type ZoneDequeSourceTextModule = ZoneDeque<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

pub type NodeDeque = ZoneDeque<*mut Node>;

impl<T: Copy> NewMove for ZoneDeque<T> {
    #[inline(always)]
    unsafe fn new_move(other: *mut Self) -> Self { ZoneDeque::<T>::new_move(other) }
}

impl<T: Copy, const N: usize, const M: isize> Dtor<(), (), (), N, M, 0> for ZoneDeque<T> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ZoneDeque::<T>::destroy::<N, M>(this) }
}

impl rt::Destroy for ZoneDeque<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<i32>) { ZoneDeque::destroy::<128, 128>(this) }
}

impl rt::Destroy for ZoneDeque<pair<*const PendingAssessment, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<pair<*const PendingAssessment, i32>>) { ZoneDeque::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<usize>) { ZoneDeque::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDequeSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDequeSourceTextModule) { ZoneDequeSourceTextModule::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<*mut BasicBlock>) { ZoneDeque::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<LoopStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<LoopStackEntry>) { ZoneDeque::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<ExceptionHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<ExceptionHandler>) { ZoneDeque::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<IteratorsStates> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<IteratorsStates>) { ZoneDeque::destroy::<12, 12>(this) }
}

impl rt::Destroy for ZoneDeque<DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<DFSStackEntry>) { ZoneDeque::destroy::<9, 9>(this) }
}

impl rt::Destroy for ZoneDeque<EffectGraphReducerNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<EffectGraphReducerNodeState>) { ZoneDeque::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<GraphReducerNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<GraphReducerNodeState>) { ZoneDeque::destroy::<32, 32>(this) }
}

impl rt::Destroy for NodeDeque {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeDeque) { NodeDeque::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<RepresentationSelectorNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RepresentationSelectorNodeState>) { ZoneDeque::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RpoNumber>) { ZoneDeque::destroy::<128, 128>(this) }
}

impl rt::Destroy for ZoneDeque<HandlerTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<HandlerTableEntry>) { ZoneDeque::destroy::<64, 64>(this) }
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

impl<T: Copy> ZoneLinkedList<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        list_2::destroy(this as *mut list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>);
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        list_2::construct(
            this as *mut list_2<T, ZoneAllocator<T>, ZoneAllocator<__list_node<T>>>,
            ZoneAllocator::<T>::new(zone),
        );
    }
}

impl ZoneLinkedList<BFEntry> {
    #[inline]
    pub unsafe fn destroy_bf_entry(this: *mut Self) { ListBFEntry::destroy_2(this as *mut ListBFEntry); }
}

impl rt::Destroy for ZoneLinkedList<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneLinkedList<u32>) { ZoneLinkedList::destroy(this) }
}

/// A wrapper subclass for std::forward_list to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneForwardList<T> {
    pub base: forward_list<T, ZoneAllocator<T>, ForwardListBaseSourceTextModule<T>>,
}

impl<const N: i32> ZoneForwardList<Handle<InState<SourceTextModule, N>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        forward_list::destroy(
            this as *mut forward_list<
                Handle<InState<SourceTextModule, N>>,
                ZoneAllocator<Handle<InState<SourceTextModule, N>>>,
                ForwardListBaseSourceTextModule<Handle<InState<SourceTextModule, N>>>,
            >,
        );
    }

    /// Constructs an empty list.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: forward_list::with_source_text_module(ZoneAllocator::<Handle<InState<SourceTextModule, N>>>::new(
                zone,
            )),
        }
    }
}

impl<const N: i32> rt::Destroy for ZoneForwardList<Handle<InState<SourceTextModule, N>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneForwardList<Handle<InState<SourceTextModule, N>>>) {
        ZoneForwardList::destroy(this)
    }
}

/// A wrapper subclass for std::priority_queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevCallSiteCandidates {
    pub base: priority_queue<*mut MaglevCallSiteInfo, ZoneVector<*mut MaglevCallSiteInfo>, MaglevCallSiteInfoCompare>,
}

impl MaglevCallSiteCandidates {
    /// Constructs an empty list.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        priority_queue::<*mut MaglevCallSiteInfo, ZoneVector<*mut MaglevCallSiteInfo>, MaglevCallSiteInfoCompare>::construct(this as *mut priority_queue<*mut MaglevCallSiteInfo, ZoneVector<*mut MaglevCallSiteInfo>, MaglevCallSiteInfoCompare>, &rt::zeroed!(MaglevCallSiteInfoCompare), &mut ZoneVector::<*mut MaglevCallSiteInfo>::new(zone));
    }
}

/// A wrapper subclass for std::queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneQueue<T> {
    pub base: queue<T, ZoneDeque<T>>,
}

impl<T: Copy> ZoneQueue<T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        queue::destroy_2::<N, M>(this as *mut queue<T, ZoneDeque<T>>);
    }

    /// Constructs an empty queue.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { queue::with_move(&mut rt::scoped(ZoneDeque::<T>::new(zone)).0) } }
    }
}

impl rt::Destroy for ZoneQueue<pair<*const PendingAssessment, i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<pair<*const PendingAssessment, i32>>) { ZoneQueue::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneQueue<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<*mut BasicBlock>) { ZoneQueue::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneQueue<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<*mut Node>) { ZoneQueue::destroy::<64, 64>(this) }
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
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        stack::destroy::<N, M>(this as *mut stack<T, ZoneDeque<T>>);
    }

    /// Constructs an empty stack.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        ZoneDeque<T>: rt::Destroy,
    {
        Self { base: { stack::<T, ZoneDeque<T>>::with_move(&mut rt::scoped(ZoneDeque::<T>::new(zone)).0) } }
    }
}

pub type ZoneStackSourceTextModule = ZoneStack<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

impl rt::Destroy for ZoneStackSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStackSourceTextModule) { ZoneStackSourceTextModule::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneStack<DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<DFSStackEntry>) { ZoneStack::destroy::<9, 9>(this) }
}

impl rt::Destroy for ZoneStack<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<*mut Node>) { ZoneStack::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneStack<RepresentationSelectorNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RepresentationSelectorNodeState>) { ZoneStack::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneStack<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RpoNumber>) { ZoneStack::destroy::<128, 128>(this) }
}

/// A wrapper subclass for std::set to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneSet<K, Compare = less<K>, T = __tree_node<K, K>> {
    pub base: set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>,
    pub _of: PhantomData<(K, Compare, T)>,
}

pub type ZoneSetAstModuleRequest = ZoneSet<
    *const AstModuleRequest,
    ModuleRequestComparer,
    __tree_node<*const AstModuleRequest, *const AstModuleRequest>,
>;

pub type ZoneSetBlock = ZoneSet<*const Block, BlockCmp, __tree_node<*const Block, *const Block>>;

impl ZoneSetBlock {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        SetBlock::construct_copy::<(), ()>(this as *mut SetBlock, other as *const SetBlock);
    }
}

impl<K: Copy, Compare: Copy> ZoneSet<K, Compare, __tree_node<K, K>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        set::destroy_3(
            this as *mut set<
                K,
                Compare,
                ZoneAllocator<K>,
                __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<__tree_node<K, K>>>,
            >,
        );
    }
}

pub type ZoneSetI32 = ZoneSet<i32, less<i32>, __tree_node_2<i32>>;

pub type ZoneSetU32 = ZoneSet<u32, less<u32>, __tree_node_2<u32>>;

impl<K: Copy> ZoneSet<K, less<K>, __tree_node_2<K>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        set::<K, less<K>, ZoneAllocator<K>, __tree_2<K, less<K>, ZoneAllocator<K>, ZoneAllocator<__tree_node_2<K>>>>::destroy(this as *mut set<K, less<K>, ZoneAllocator<K>, __tree_2<K, less<K>, ZoneAllocator<K>, ZoneAllocator<__tree_node_2<K>>>>);
    }
}

pub type ZoneSetSourceTextModule = ZoneSet<
    Handle<SourceTextModule>,
    AsyncEvaluationOrdinalCompare,
    __tree_node<Handle<SourceTextModule>, Handle<SourceTextModule>>,
>;

pub type ZoneSetCodeAssemblerVariableImpl = ZoneSet<
    *mut CodeAssemblerVariableImpl,
    ImplComparator,
    __tree_node<*mut CodeAssemblerVariableImpl, *mut CodeAssemblerVariableImpl>,
>;

pub type ZoneSetInstructionOperand =
    ZoneSet<InstructionOperand, OperandAsKeyLess, __tree_node<InstructionOperand, InstructionOperand>>;

pub type ZoneSetJSInliningHeuristicCandidate = ZoneSet<
    JSInliningHeuristicCandidate,
    CandidateCompare,
    __tree_node<JSInliningHeuristicCandidate, JSInliningHeuristicCandidate>,
>;

pub type NodeSet = ZoneSet<*mut Node, less<*mut Node>, __tree_node<*mut Node, *mut Node>>;

pub type ZoneSetRpoNumber = ZoneSet<RpoNumber, less<RpoNumber>, __tree_node_2<RpoNumber>>;

pub type ZoneSetOpIndex = ZoneSet<OpIndex, less<OpIndex>, __tree_node_2<OpIndex>>;

pub type StoreInfoSet =
    ZoneSet<StoreLoadInfo<StoreOp>, StoreInfoCompare, __tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>;

impl<K: Copy, Compare: Copy, T: Copy> ZoneSet<K, Compare, T> {
    /// Constructs an empty set.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        set::<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>::construct_with_comp_comp(this as *mut set<K, Compare, ZoneAllocator<K>, __tree_2<K, Compare, ZoneAllocator<K>, ZoneAllocator<T>>>, rt::zeroed::<Compare>(), ZoneAllocator::<K>::new(zone));
    }
}

impl rt::Destroy for ZoneSetBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetBlock) { ZoneSetBlock::destroy(this) }
}

impl rt::Destroy for ZoneSetSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetSourceTextModule) { ZoneSetSourceTextModule::destroy(this) }
}

impl rt::Destroy for NodeSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut NodeSet) { NodeSet::destroy(this) }
}

impl rt::Destroy for ZoneSetRpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetRpoNumber) { ZoneSetRpoNumber::destroy(this) }
}

impl rt::Destroy for StoreInfoSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreInfoSet) { StoreInfoSet::destroy(this) }
}

impl rt::Destroy for ZoneSet<*mut ValueNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet<*mut ValueNode>) { <ZoneSet<*mut ValueNode>>::destroy(this) }
}

/// A wrapper subclass for std::multiset to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultiset {
    pub base: MultisetLiveRange,
}

impl ZoneMultiset {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultisetLiveRange::destroy(this as *mut MultisetLiveRange); }

    /// Constructs an empty multiset.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        MultisetLiveRange::construct_with_comp(
            this as *mut MultisetLiveRange,
            rt::zeroed!(UnhandledLiveRangeOrdering),
            ZoneAllocator::new(zone),
        );
    }
}

/// A wrapper subclass for std::map to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMap<K, V, Compare = less<K>> {
    pub base: MapPairZoneAllocator<K, V, Compare, __tree_node<__value_type<K, V>, pair<K, V>>>,
    pub _of: PhantomData<(K, V, Compare)>,
}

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

pub type ZoneMapAstRawString =
    ZoneMap<*const AstRawString, pair<*const AstRawString, ScannerLocation>, ImportAttributesKeyComparer>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapLess<K, V> {
    pub base: MapPairZoneAllocator<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>,
    pub _of: PhantomData<(K, V)>,
}

impl ZoneMapLess<i32, i32> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        MapI32I32ZoneAllocator::construct_move(
            this as *mut MapI32I32ZoneAllocator,
            other as *mut MapI32I32ZoneAllocator,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<V: Copy> ZoneMapLess<i32, V> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        unique_ptr_2<
            __tree_node_2<__value_type<i32, V>, pair<i32, V>>,
            __tree_node_destructor<ZoneAllocator<__tree_node_2<__value_type<i32, V>, pair<i32, V>>>>,
        >: rt::Destroy,
        __tree_2<
            __value_type<i32, V>,
            __map_value_compare<i32, pair<i32, V>, less<i32>>,
            ZoneAllocator<pair<i32, V>>,
            ZoneAllocator<__tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
        >: AssignFromTree<__tree_node_2<__value_type<i32, V>, pair<i32, V>>, i32, V>
            + ConstructFromTreeBlock<__tree_node_2<__value_type<i32, V>, pair<i32, V>>, pair<i32, V>>,
    {
        MapPairZoneAllocator::assign(
            this as *mut MapPairZoneAllocator<i32, V, less<i32>, __tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
            other as *const MapPairZoneAllocator<i32, V, less<i32>, __tree_node_2<__value_type<i32, V>, pair<i32, V>>>,
        );
        this
    }
}

impl<K: Copy, V: Copy> ZoneMapLess<K, V> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapPairZoneAllocator::<K, V, less<K>, __tree_node_2<__value_type<K, V>, pair<K, V>>>::destroy(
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

impl<K: Copy, V: Copy> ZoneMap<K, V, less<K>> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        __tree_2<
            __value_type<K, V>,
            __map_value_compare<K, pair<K, V>, less<K>>,
            ZoneAllocator<pair<K, V>>,
            ZoneAllocator<__tree_node<__value_type<K, V>, pair<K, V>>>,
        >: CopyAssignTree<__tree_node<__value_type<K, V>, pair<K, V>>>
            + CopyConstructTree<__tree_node<__value_type<K, V>, pair<K, V>>>,
    {
        MapPairZoneAllocator::assign(
            this as *mut MapPairZoneAllocator<K, V, less<K>, __tree_node<__value_type<K, V>, pair<K, V>>>,
            other as *const MapPairZoneAllocator<K, V, less<K>, __tree_node<__value_type<K, V>, pair<K, V>>>,
        );
        this
    }
}

pub type ZoneMapBranchCondition = ZoneMap<pair<*mut Node, usize>, BranchCondition, less<pair<*mut Node, usize>>>;

pub type ZoneMapNodeWithType = ZoneMap<pair<*mut Node, usize>, NodeWithType, less<pair<*mut Node, usize>>>;

pub type DelayedInsertionMap =
    ZoneMap<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand, DelayedInsertionMapCompare>;

pub type ZoneMapI32 =
    ZoneMap<tuple<SlotKind, i32, *const rt::c_void>, i32, less<tuple<SlotKind, i32, *const rt::c_void>>>;

pub type CharacterClassStrings = ZoneMap<ConstVector<u32>, *mut Tree, CharacterClassStringLess>;

pub type ZoneMapMapRefZoneVector = ZoneMap<MapRef, ZoneVector<MapRef>, less<MapRef>>;

pub type ZoneMapMapRefZoneCompactSet = ZoneMap<*mut Node, ZoneCompactSet<MapRef>, less<*mut Node>>;

impl<V: Copy> ZoneMap<*mut Node, V, less<*mut Node>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        __tree_2<
            __value_type<*mut Node, V>,
            __map_value_compare<*mut Node, pair<*mut Node, V>, less<*mut Node>>,
            ZoneAllocator<pair<*mut Node, V>>,
            ZoneAllocator<__tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>>,
        >: CopyConstructTree<__tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>>,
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
            other
                as *const MapPairZoneAllocator<
                    *mut Node,
                    V,
                    less<*mut Node>,
                    __tree_node<__value_type<*mut Node, V>, pair<*mut Node, V>>,
                >,
        );
    }
}

pub type ZoneMapNodeFieldInfo =
    ZoneMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>, less<*mut Node>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapNodeFieldOrElementValue {
    pub base: MapNodePersistentMapNodeFieldOrElementValue,
}

impl ZoneMap<*mut ValueNode, BoundsCheckInfo> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        MapBoundsCheckInfo::construct_move(this as *mut MapBoundsCheckInfo, other as *mut MapBoundsCheckInfo);
    }
}

pub type ZoneMapI32ZoneList =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u8, { ParseMode::BuildAST as i32 }>>;

pub type ZoneMapI32ZoneList_2 =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u8, { ParseMode::VerifySyntax as i32 }>>;

pub type ZoneMapI32ZoneList_3 =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u16, { ParseMode::BuildAST as i32 }>>;

pub type ZoneMapI32ZoneList_4 =
    ZoneMap<*mut Capture, *mut ZoneList<i32>, CaptureNameLess<u16, { ParseMode::VerifySyntax as i32 }>>;

rt::forward!(ZoneMapLess<i32, i32> as Ctor<*mut ZoneMapLess<i32, i32>, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);

impl<K: Copy, V: Copy> Dtor<(), (), (), 0, 0, 0> for ZoneMapLess<K, V> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ZoneMapLess::<K, V>::destroy(this) }
}

impl<K: Copy, V: Copy, Compare: Copy> rt::Destroy for ZoneMap<K, V, Compare> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneMap<K, V, Compare>) { ZoneMap::destroy(this) }
}

impl rt::Destroy for ZoneMapLess<u32, MovableLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneMapLess<u32, MovableLabel>) { ZoneMapLess::destroy(this) }
}

impl<K: Copy, V: Copy, Compare: Copy> ConstructWithZone for ZoneMap<K, V, Compare> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { ZoneMap::<K, V, Compare>::construct(this, zone) }
}

impl<K: Copy, V: Copy> ConstructWithZone for ZoneMapLess<K, V> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { ZoneMapLess::<K, V>::construct(this, zone) }
}

/// A wrapper subclass for std::unordered_map to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedMap<K, V, Hash, KeyEqual = equal_to<K>> {
    pub base: UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>,
    pub _of: PhantomData<(K, V, Hash, KeyEqual)>,
}

impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapPairZoneAllocator::destroy(this as *mut UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        UnorderedMapPairZoneAllocator::destroy_2(this as *mut UnorderedMapPairZoneAllocator<K, V, Hash, KeyEqual>);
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

pub type ZoneUnorderedMapSimd128ReplaceLaneOp =
    ZoneUnorderedMap<*const LoadOp, *const Simd128ReplaceLaneOp, hash<*const LoadOp>, equal_to<*const LoadOp>>;

pub type ZoneUnorderedMapOpIndexSimd128ReplaceLaneOp = ZoneUnorderedMap<
    *const Simd128ReplaceLaneOp,
    OpIndex,
    hash<*const Simd128ReplaceLaneOp>,
    equal_to<*const Simd128ReplaceLaneOp>,
>;

pub type ZoneUnorderedMapBlock = ZoneUnorderedMap<
    *const maglev_basic_block::BasicBlock,
    *mut Block,
    hash<*const maglev_basic_block::BasicBlock>,
    equal_to<*const maglev_basic_block::BasicBlock>,
>;

pub type ZoneUnorderedMapOpIndexNodeBase =
    ZoneUnorderedMap<*const NodeBase, OpIndex, hash<*const NodeBase>, equal_to<*const NodeBase>>;

pub type ZoneUnorderedMapOpIndexDoublyThreadedList =
    ZoneUnorderedMap<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, OffsetListTraits>, hash<i32>>;

pub type ConstantMap = ZoneUnorderedMap<i32, Constant, hash<i32>>;

pub type ZoneUnorderedMapValueNode = ZoneUnorderedMap<i32, SnapshotTableKey<*const ValueNode, NoKeyData>, hash<i32>>;

pub type ZoneUnorderedMapNodeIsize = ZoneUnorderedMap<isize, *mut Node, hash<isize>, equal_to<isize>>;

pub type ZoneUnorderedMapNodeI32 =
    ZoneUnorderedMap<pair<i32, i8>, *mut Node, hash<pair<i32, i8>>, equal_to<pair<i32, i8>>>;

pub type ZoneUnorderedMapNodeIsizePair =
    ZoneUnorderedMap<pair<isize, i8>, *mut Node, hash<pair<isize, i8>>, equal_to<pair<isize, i8>>>;

impl ZoneUnorderedMap<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        <UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>>::construct_copy(
            this as *mut UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
            other as *const UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>>::construct_move(
            this as *mut UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
            other as *mut UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        <UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>>::assign(
            this as *mut UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
            other as *const UnorderedMapPairZoneAllocator<TupleValueNode, *mut maglev_ir::Node, hash<TupleValueNode>>,
        );
        this
    }
}

pub type ZoneUnorderedMapFixedUInt16Array = ZoneUnorderedMap<u32, Handle<FixedUInt16Array>, hash<u32>>;

pub type ZoneUnorderedMapCharacterRange = ZoneUnorderedMap<u32, *mut ZoneList<CharacterRange>, hash<u32>>;

pub type ZoneUnorderedMapModuleTypeIndex =
    ZoneUnorderedMap<FunctionSig, ModuleTypeIndex, hash<FunctionSig>, equal_to<FunctionSig>>;

pub type ZoneUnorderedMapBool = ZoneUnorderedMap<*mut Node, bool, hash<*mut Node>, equal_to<*mut Node>>;

pub type ZoneUnorderedMapI32 = ZoneUnorderedMap<*mut Node, i32, hash<*mut Node>, equal_to<*mut Node>>;

pub type ZoneUnorderedMapNodeVector = ZoneUnorderedMap<*mut Node, NodeVector, hash<*mut Node>, equal_to<*mut Node>>;

pub type ZoneUnorderedMapGapJumpRecordRecord =
    ZoneUnorderedMap<RpoNumber, ZoneVector<GapJumpRecordRecord>, RpoNumberHash, equal_to<RpoNumber>>;

pub type ZoneUnorderedMapPackNodeZoneVector =
    ZoneUnorderedMap<OpIndex, ZoneVector<*mut PackNode>, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapShufflePackNode =
    ZoneUnorderedMap<OpIndex, ZoneVector<*mut ShufflePackNode>, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapPackNode = ZoneUnorderedMap<OpIndex, *mut PackNode, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapBaseData = ZoneUnorderedMap<OpIndex, BaseData, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapValueType = ZoneUnorderedMap<OpIndex, ValueType, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedMapOpIndexSnapshotTableKey = ZoneUnorderedMap<
    WasmMemoryAddress,
    SnapshotTableKeyOpIndex_2,
    hash<WasmMemoryAddress>,
    equal_to<WasmMemoryAddress>,
>;

pub type ZoneUnorderedMapInlinedAllocation = ZoneUnorderedMap<
    *mut InlinedAllocation,
    *mut ZoneUnorderedSetInlinedAllocation,
    hash<*mut InlinedAllocation>,
    equal_to<*mut InlinedAllocation>,
>;

impl rt::Destroy for ZoneUnorderedMapCharacterRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedMapCharacterRange) { ZoneUnorderedMapCharacterRange::destroy(this) }
}

/// A wrapper subclass for std::unordered_set to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneUnorderedSet<K, Hash, KeyEqual> {
    pub base: unordered_set<K, Hash, KeyEqual, ZoneAllocator<K>, HashTableZoneAllocator<K, Hash, KeyEqual, K>>,
    pub _of: PhantomData<(K, Hash, KeyEqual)>,
}

impl<K: Copy, Hash: Copy, KeyEqual: Copy> ZoneUnorderedSet<K, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unordered_set::destroy(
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
        unordered_set::construct_with_n_hf(
            this as *mut unordered_set<
                K,
                Hash,
                KeyEqual,
                ZoneAllocator<K>,
                HashTableZoneAllocator<K, Hash, KeyEqual, K>,
            >,
            bucket_count,
            &rt::zeroed::<Hash>(),
            &rt::zeroed::<KeyEqual>(),
            &ZoneAllocator::<K>::new(zone),
        );
    }
}

pub type ZoneUnorderedSetOperation =
    ZoneUnorderedSet<*const Operation, hash<*const Operation>, equal_to<*const Operation>>;

pub type ZoneUnorderedSetString = ZoneUnorderedSet<Handle<String>, HandleHash<String>, HandleEqualTo<String>>;

pub type ZoneUnorderedSetSourceTextModule =
    ZoneUnorderedSet<Tagged<SourceTextModule>, ModuleHash, equal_to<Tagged<SourceTextModule>>>;

pub type ZoneUnorderedSetNode = ZoneUnorderedSet<*mut Node, hash<*mut Node>, equal_to<*mut Node>>;

pub type ZoneUnorderedSetOpIndex = ZoneUnorderedSet<OpIndex, hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneUnorderedSetInlinedAllocation =
    ZoneUnorderedSet<*mut InlinedAllocation, hash<*mut InlinedAllocation>, equal_to<*mut InlinedAllocation>>;

impl<K: Copy, Hash: Copy> rt::Destroy for ZoneUnorderedSet<K, Hash, equal_to<K>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedSet<K, Hash, equal_to<K>>) { ZoneUnorderedSet::destroy(this) }
}

/// A wrapper subclass for std::multimap to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultimap {
    pub base: MultimapSourceTextModuleDescriptorEntry,
}

impl ZoneMultimap {
    /// Constructs an empty multimap.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        MultimapSourceTextModuleDescriptorEntry::construct_with_comp(
            this as *mut MultimapSourceTextModuleDescriptorEntry,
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

impl<T: Copy, const SIZE: usize> SmallZoneVector<T, SIZE> {
    #[inline]
    pub unsafe fn construct_move<const N: usize>(this: *mut Self, other: *mut Self)
    where
        SmallVectorZoneAllocator<T, SIZE>: AssignMove,
    {
        SmallVectorZoneAllocator::<T, SIZE>::construct_move::<N>(
            this as *mut SmallVectorZoneAllocator<T, SIZE>,
            other as *mut SmallVectorZoneAllocator<T, SIZE>,
        );
    }

    /// Constructs an empty small vector.
    #[inline]
    pub unsafe fn construct<const N: usize>(this: *mut Self, zone: *mut Zone) {
        SmallVectorZoneAllocator::construct::<N>(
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

impl SmallZoneVector<ShuffleWindow, 8> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        SmallVectorZoneAllocator::<ShuffleWindow, 8>::construct_copy(
            this as *mut SmallVectorZoneAllocator<ShuffleWindow, 8>,
            other as *const SmallVectorZoneAllocator<ShuffleWindow, 8>,
        );
    }
}

impl SmallZoneVector<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign(
            this as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>,
            other as *const SmallVectorZoneAllocator<LiftoffVarState, 16>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign_move(
            this as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>,
            other as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>,
        );
        this
    }
}

impl<T: Copy, const SIZE: usize, const N: usize> Ctor<*mut Zone, N, (), (), (), (), (), (), (), (), (), ()>
    for SmallZoneVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, zone: *mut Zone) { SmallZoneVector::<T, SIZE>::construct::<N>(this, zone) }
}

/// Used by SmallZoneMap below. Essentially a closure around placement-new of
/// the "full" fallback ZoneMap. Called once SmallMap grows beyond ARRAY_SIZE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapInit<ZoneMap> {
    pub zone: *mut Zone,
    pub _of: PhantomData<ZoneMap>,
}

pub type ZoneMapInitMigrateMovesDummy = ZoneMapInit<ZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>>>;

pub type ZoneMapInitUsize = ZoneMapInit<ZoneMap<MoveKey, usize, less<MoveKey>>>;

pub type ZoneMapInitChooseOneOfTwoPredecessorStatesDummy =
    ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, ChooseOneOfTwoPredecessorStatesDummy, less<*mut TopLevelLiveRange>>>;

pub type ZoneMapInitI32 = ZoneMapInit<ZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>>>;

impl<T: Copy, U: Copy, V: Copy> ZoneMapInit<ZoneMap<T, U, V>> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, _of: PhantomData } }

    #[inline]
    pub unsafe fn call(self, map: *mut ZoneMap<T, U, V>) { ZoneMap::construct(map, self.zone); }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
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
    T = SmallMap_2<ZoneMap<K, V, Compare>, 16, equal_to<K>, ZoneMapInit<ZoneMap<K, V, Compare>>, K, V>,
> {
    pub base: T,
    pub _of: PhantomData<(K, V, Compare)>,
}

pub type SmallZoneMapMoveKey = SmallZoneMap<MoveKey, MigrateMovesDummy, less<MoveKey>, SmallMapMigrateMovesDummy>;

impl<K: Copy, V: Copy, Compare: Copy, T: Copy> SmallZoneMap<K, V, Compare, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy_2,
    {
        <T as Destroy_2>::destroy(this as *mut T);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone)
    where
        T: Construct<K, V, Compare>,
    {
        <T as Construct<K, V, Compare>>::construct(this as *mut T, ZoneMapInit::<ZoneMap<K, V, Compare>>::new(zone));
    }
}

pub type SmallZoneMapTopLevelLiveRange = SmallZoneMap<
    *mut TopLevelLiveRange,
    ChooseOneOfTwoPredecessorStatesDummy,
    less<*mut TopLevelLiveRange>,
    SmallMapChooseOneOfTwoPredecessorStatesDummy,
>;

pub type RangeRegisterSmallMap =
    SmallZoneMap<*mut TopLevelLiveRange, i32, less<*mut TopLevelLiveRange>, SmallMapI32TopLevelLiveRange>;

impl<K: Copy, V: Copy, Compare: Copy, T: Copy> rt::Destroy for SmallZoneMap<K, V, Compare, T>
where
    T: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallZoneMap<K, V, Compare, T>) { SmallZoneMap::<K, V, Compare, T>::destroy(this) }
}

pub trait Construct<T, U, V>: Sized {
    unsafe fn construct(this: *mut Self, functor: ZoneMapInit<ZoneMap<T, U, V>>);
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

pub type ZoneAbslFlatHashMapI32 =
    ZoneAbslFlatHashMap<*const AstRawString, i32, HashEqHash<*const AstRawString>, HashEqEq<*const AstRawString>>;

impl<K: Copy, V: Copy, Hash: Copy, KeyEqual: Copy> ZoneAbslFlatHashMap<K, V, Hash, KeyEqual> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>: POf,
    {
        flat_hash_map::destroy::<0>(
            this as *mut flat_hash_map<
                K,
                V,
                Hash,
                KeyEqual,
                ZoneAllocator<pair<K, V>>,
                raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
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
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
        >::construct::<false>(
            this as *mut flat_hash_map<
                K,
                V,
                Hash,
                KeyEqual,
                ZoneAllocator<pair<K, V>>,
                raw_hash_set<FlatHashMapPolicy<K, V>, Hash, KeyEqual, ZoneAllocator<pair<K, V>>>,
            >,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMapSourcePosition = ZoneAbslFlatHashMap<
    *const Instruction,
    SourcePosition,
    HashEqHash<*const Instruction>,
    HashEqEq<*const Instruction>,
>;

pub type ZoneAbslFlatHashMapAllocateOp = ZoneAbslFlatHashMap<
    *const AllocateOp,
    *const AllocateOp,
    HashEqHash<*const AllocateOp>,
    HashEqEq<*const AllocateOp>,
>;

pub type ZoneAbslFlatHashMapU32AllocateOp =
    ZoneAbslFlatHashMap<*const AllocateOp, u32, HashEqHash<*const AllocateOp>, HashEqEq<*const AllocateOp>>;

pub type ZoneAbslFlatHashMapBasicBlockBasicBlock = ZoneAbslFlatHashMap<
    *const maglev_basic_block::BasicBlock,
    *const maglev_basic_block::BasicBlock,
    HashEqHash<*const maglev_basic_block::BasicBlock>,
    HashEqEq<*const maglev_basic_block::BasicBlock>,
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

pub type ZoneAbslFlatHashMapU32U32 = ZoneAbslFlatHashMap<u32, u32, Hash<u32>, equal_to<u32>>;

impl<K: Copy, V: Copy> ZoneAbslFlatHashMap<K, V, Hash<K>, equal_to<K>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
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
        >::destroy_2(
            this as *mut flat_hash_map<
                K,
                V,
                Hash<K>,
                equal_to<K>,
                ZoneAllocator<pair<K, V>>,
                raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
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
            raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
        >::construct::<true>(
            this as *mut flat_hash_map<
                K,
                V,
                Hash<K>,
                equal_to<K>,
                ZoneAllocator<pair<K, V>>,
                raw_hash_set<FlatHashMapPolicy<K, V>, Hash<K>, equal_to<K>, ZoneAllocator<pair<K, V>>>,
            >,
            bucket_count,
            rt::zeroed::<Hash<K>>(),
            rt::zeroed::<equal_to<K>>(),
            ZoneAllocator::<pair<K, V>>::new(zone),
        );
    }
}

pub type ZoneAbslFlatHashMapBlockPhis =
    ZoneAbslFlatHashMap<*mut Block, BlockPhis, HashEqHash<*mut Block>, HashEqEq<*mut Block>>;

pub type ZoneAbslFlatHashMapVariable =
    ZoneAbslFlatHashMap<BlockIndex, OptionalVariable, Hash<BlockIndex>, equal_to<BlockIndex>>;

pub type ZoneAbslFlatHashMapOpIndexSnapshotTableKey =
    ZoneAbslFlatHashMap<MemoryAddress, SnapshotTableKeyOpIndex, Hash<MemoryAddress>, equal_to<MemoryAddress>>;

pub type ZoneAbslFlatHashMapOpIndexZoneVector =
    ZoneAbslFlatHashMap<OpIndex, ZoneVector<OpIndex>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapBaseData =
    ZoneAbslFlatHashMap<OpIndex, late_load_elimination_reducer::BaseData, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapBlockIndex = ZoneAbslFlatHashMap<OpIndex, BlockIndex, Hash<OpIndex>, equal_to<OpIndex>>;

impl ZoneAbslFlatHashMapBlockIndex {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: FlatHashMapBlockIndex::new_move::<false, map_slot_type<OpIndex, BlockIndex>, (), ()>(
                other as *mut FlatHashMapBlockIndex,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        FlatHashMapBlockIndex::assign_move(this as *mut FlatHashMapBlockIndex, other as *mut FlatHashMapBlockIndex);
        this
    }
}

pub type ZoneAbslFlatHashMapBool =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<bool, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapMapMaskAndOr =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapValueType =
    ZoneAbslFlatHashMap<OpIndex, SnapshotTableKey<ValueType, NoKeyData>, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapStringEscapeAnalysisReducerDeduplicator =
    ZoneAbslFlatHashMap<OpIndex, *mut StringEscapeAnalysisReducerDeduplicator, Hash<OpIndex>, equal_to<OpIndex>>;

pub type ZoneAbslFlatHashMapElidedStringPart =
    ZoneAbslFlatHashMap<V<String>, pair<ElidedStringPart, ElidedStringPart>, Hash<V<String>>, equal_to<V<String>>>;

impl ZoneAbslFlatHashMapElidedStringPart {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        FlatHashMapElidedStringPart::destroy_string(this as *mut FlatHashMapElidedStringPart);
    }
}

pub type ZoneAbslFlatHashMapPhiPair = ZoneAbslFlatHashMap<
    *mut maglev_basic_block::BasicBlock,
    *mut ZoneVector<pair<*mut Phi, Key>>,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

pub type ZoneAbslFlatHashMapMaybeSnapshot = ZoneAbslFlatHashMap<
    *mut maglev_basic_block::BasicBlock,
    MaybeSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

pub type ZoneAbslFlatHashMapBasicBlockBasicBlock_2 = ZoneAbslFlatHashMap<
    *mut maglev_basic_block::BasicBlock,
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

pub type ZoneAbslFlatHashMapRegister =
    ZoneAbslFlatHashMap<*mut DeoptFrame, pair<Register, i32>, HashEqHash<*mut DeoptFrame>, HashEqEq<*mut DeoptFrame>>;

pub type ZoneAbslFlatHashMapBasicBlockInlinedAllocation = ZoneAbslFlatHashMap<
    *mut InlinedAllocation,
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
>;

pub type Candidates = ZoneAbslFlatHashMap<
    *mut InlinedAllocation,
    CandidateStatus,
    HashEqHash<*mut InlinedAllocation>,
    HashEqEq<*mut InlinedAllocation>,
>;

pub type ZoneAbslFlatHashMapValueNodeLoadTaggedField = ZoneAbslFlatHashMap<
    *mut LoadTaggedField,
    *mut ValueNode,
    HashEqHash<*mut LoadTaggedField>,
    HashEqEq<*mut LoadTaggedField>,
>;

pub type ZoneAbslFlatHashMapSnapshotTableSnapshot = ZoneAbslFlatHashMap<
    *mut NodeBase,
    SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    HashEqHash<*mut NodeBase>,
    HashEqEq<*mut NodeBase>,
>;

pub type ZoneAbslFlatHashMapKey = ZoneAbslFlatHashMap<ObjectField, Key, Hash<ObjectField>, equal_to<ObjectField>>;

pub type ZoneAbslFlatHashMapValueNodeSnapshotTableKey = ZoneAbslFlatHashMap<
    *mut Phi,
    SnapshotTableKey<*mut ValueNode, NoKeyData>,
    HashEqHash<*mut Phi>,
    HashEqEq<*mut Phi>,
>;

pub type ZoneAbslFlatHashMapPhi = ZoneAbslFlatHashMap<*mut Phi, *mut Phi, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>>;

pub type ZoneAbslFlatHashMapIsize =
    ZoneAbslFlatHashMap<*mut ValueNode, isize, HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>>;

pub type ZoneAbslFlatHashMapBasicBlockValueNode = ZoneAbslFlatHashMap<
    *mut ValueNode,
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut ValueNode>,
    HashEqEq<*mut ValueNode>,
>;

pub type ZoneAbslFlatHashMapValueNodeValueNode =
    ZoneAbslFlatHashMap<*mut ValueNode, *mut ValueNode, HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>>;

impl<K: Copy, V: Copy> rt::Destroy for ZoneAbslFlatHashMap<K, V, HashEqHash<K>, HashEqEq<K>>
where
    raw_hash_set<FlatHashMapPolicy<K, V>, HashEqHash<K>, HashEqEq<K>, ZoneAllocator<pair<K, V>>>: POf,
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

pub type ZoneAbslFlatHashSetU32 = ZoneAbslFlatHashSet<u32, Hash<u32>, equal_to<u32>>;

impl<K: Copy> ZoneAbslFlatHashSet<K, Hash<K>, equal_to<K>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        raw_hash_set<FlatHashSetPolicy<K>, Hash<K>, equal_to<K>, ZoneAllocator<K>>: POf,
    {
        flat_hash_set::<
            K,
            Hash<K>,
            equal_to<K>,
            ZoneAllocator<K>,
            raw_hash_set<FlatHashSetPolicy<K>, Hash<K>, equal_to<K>, ZoneAllocator<K>>,
        >::destroy(
            this as *mut flat_hash_set<
                K,
                Hash<K>,
                equal_to<K>,
                ZoneAllocator<K>,
                raw_hash_set<FlatHashSetPolicy<K>, Hash<K>, equal_to<K>, ZoneAllocator<K>>,
            >,
        );
    }
}

pub type ZoneAbslFlatHashSetNone = ZoneAbslFlatHashSet<V<None_>, Hash<V<None_>>, equal_to<V<None_>>>;

pub type ZoneAbslFlatHashSetBasicBlock = ZoneAbslFlatHashSet<
    *mut maglev_basic_block::BasicBlock,
    HashEqHash<*mut maglev_basic_block::BasicBlock>,
    HashEqEq<*mut maglev_basic_block::BasicBlock>,
>;

impl<T: Copy> ZoneAbslFlatHashSet<*mut T, HashEqHash<*mut T>, HashEqEq<*mut T>> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            base: flat_hash_set::new_move::<false, *mut T, (), (), false>(
                other
                    as *mut flat_hash_set<
                        *mut T,
                        HashEqHash<*mut T>,
                        HashEqEq<*mut T>,
                        ZoneAllocator<*mut T>,
                        raw_hash_set<
                            FlatHashSetPolicy<*mut T>,
                            HashEqHash<*mut T>,
                            HashEqEq<*mut T>,
                            ZoneAllocator<*mut T>,
                        >,
                    >,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        raw_hash_set<FlatHashSetPolicy<*mut T>, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<*mut T>>: POf,
    {
        flat_hash_set::destroy_2::<0>(
            this as *mut flat_hash_set<
                *mut T,
                HashEqHash<*mut T>,
                HashEqEq<*mut T>,
                ZoneAllocator<*mut T>,
                raw_hash_set<FlatHashSetPolicy<*mut T>, HashEqHash<*mut T>, HashEqEq<*mut T>, ZoneAllocator<*mut T>>,
            >,
        );
    }
}

pub type ZoneAbslFlatHashSetDeoptFrame =
    ZoneAbslFlatHashSet<*mut DeoptFrame, HashEqHash<*mut DeoptFrame>, HashEqEq<*mut DeoptFrame>>;

pub type ZoneAbslFlatHashSetPhi = ZoneAbslFlatHashSet<*mut Phi, HashEqHash<*mut Phi>, HashEqEq<*mut Phi>>;

pub type ZoneAbslFlatHashSetValueNode =
    ZoneAbslFlatHashSet<*mut ValueNode, HashEqHash<*mut ValueNode>, HashEqEq<*mut ValueNode>>;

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
            raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
        >::construct(
            this as *mut flat_hash_set<
                K,
                Hash,
                KeyEqual,
                ZoneAllocator<K>,
                raw_hash_set<FlatHashSetPolicy<K>, Hash, KeyEqual, ZoneAllocator<K>>,
            >,
            bucket_count,
            rt::zeroed::<Hash>(),
            rt::zeroed::<KeyEqual>(),
            ZoneAllocator::<K>::new(zone),
        );
    }
}

impl rt::Destroy for ZoneAbslFlatHashSetValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSetValueNode) { ZoneAbslFlatHashSetValueNode::destroy(this) }
}

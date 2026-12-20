// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/turbolev-escape-analysis.cc, src/maglev/turbolev-escape-analysis.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::absl::functional::function_ref::{FunctionRef_4, New};
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashConstIteratorInlinedAllocation, ne_hash_const_iterator};
use crate::lib::initializer_list::InitializerListSnapshotTableSnapshot_6;
use crate::lib::iterator::{ne_ptr, reverse_iterator};
use crate::lib::memory::ConstructAt;
use crate::lib::optional::{OptionalMoveBaseOpProperties, optional, optional_2};
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::unordered_map::{UnorderedMapInlinedAllocation, UnorderedMapVirtualObjectValueNode, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetInlinedAllocation;
use crate::lib::utility::{PairNodeBasePtr, pair};
use crate::lib::vector::VectorVirtualObject_2;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, fatal, unreachable};
use crate::src::base::small_vector::{SmallVector, SmallVectorSnapshotTableSnapshot4};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, HeapObjectRef, JSFunctionRef, MapRef, ObjectRef, OptionalRef, eq_object_ref,
};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::turbolev_graph_builder;
use crate::src::compiler::turboshaft::index::AbslHashValue;
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoChangeCallback, SnapshotTableKeyObjectField, SnapshotTableObjectField, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::turbolev_graph_builder::Call;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::{
    maglev_code_generator, maglev_inlining, maglev_interpreter_frame_state, maglev_post_hoc_optimizations_processors,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, NodeMultiProcessorFieldValuesRestorer, ProcessResult, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::{CompactInterpreterFrameState, MergePointInterpreterFrameState};
use crate::src::maglev::maglev_ir::{
    AssertEscapeAnalysisElided, AssumeMap, BranchControlNode, BranchIfReferenceEqual, BuiltinContinuationDeoptFrame,
    CheckMaps, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, ConstructInvokeStubDeoptFrame, DeoptFrame,
    DeoptInfo, ElementsInput, FrameType, IndexInput, InlinedAllocation, InlinedArgumentsDeoptFrame, Input,
    Int32Constant, InterpretedDeoptFrame, Jump, JumpLoop, LazyDeoptInfo, LoadFixedArrayElement,
    LoadFixedDoubleArrayElement, LoadFloat64, LoadTaggedField, Maps, Node, NodeBase, NodeBaseInputsClosure,
    ObjectLayout, OpProperties, Opcode, Phi, ReceiverInput, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFixedDoubleArrayElementT, StoreFloat64,
    StoreInt32, StoreMap, StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, UnconditionalControlNode,
    ValueInput, ValueNode, ValueRepresentation, VirtualObject, VirtualObjectList,
};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{ConstructMove, Destroy_2};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{Process_21, Process_28};
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer};
use crate::src::maglev::maglev_truncation::Construct;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, MAX_LENGTH, PrimitiveArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashMapBasicBlockInlinedAllocation, ZoneAbslFlatHashMapCandidateStatus, ZoneAbslFlatHashMapKey,
    ZoneAbslFlatHashMapMaybeSnapshot, ZoneAbslFlatHashMapPhiPtrPairZoneVectorPtr,
    ZoneAbslFlatHashMapSnapshotTableSnapshot, ZoneAbslFlatHashMapValueNodePtrLoadTaggedField,
    ZoneAbslFlatHashSetValueNode, ZoneUnorderedMapInlinedAllocation, ZoneUnorderedSetInlinedAllocation, ZoneVector,
    ZoneVectorPhi,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetVirtualObject};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call_2, EqualElement, HashElementHashEqHash_22, HashKey, MapSlotTypeSnapshotTableSnapshotNodeBase, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapBasicBlockMaybeSnapshot, RawHashMapBasicBlockPhi, RawHashMapInlinedAllocationBasicBlock,
    RawHashMapInlinedAllocationCandidateStatus, RawHashMapLoadTaggedField, RawHashMapNodeBase, RawHashMapObjectField,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmall, RawHashSetBasicBlockPtrPairZoneAllocatorPhi, RawHashSetConstIteratorInlinedAllocation,
    RawHashSetInlinedAllocationCandidateStatus, RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi,
    RawHashSetIteratorInlinedAllocationCandidateStatus, RawHashSetIteratorLoadTaggedField,
    RawHashSetIteratorObjectField, RawHashSetLoadTaggedField, RawHashSetNodeBase, RawHashSetObjectField,
    RawHashSetValueNodePtrZoneAllocator, ne_4, ne_const_iterator, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashStateBase, MixingHashState};
use rt::offset_of;

// Design doc:
// https://docs.google.com/document/d/1pUpSxmyUAje8lXQf22cTUTIwGPbZQvIrZ7qPv_QEdDs/edit?usp=sharing

// # Summary
//
// The goal of escape analysis is to remove allocations that don't escape the
// current function (which means that they are not visible outside of the
// current function). For instance, in this function
//
//     function foo() {
//       let obj = { a : 42 };
//       return obj.a;
//     }
//
// `obj` doesn't escape and its definition (allocation+initialization) can thus
// be removed from the graph, after which the function would become a simple
//
//     function foo() {
//       return 42;
//     }
//
//
// # Implementation
//
// Escape Analysis happens in 3 phases:
//
//   * `AnalyzerPrePass` does a single forward pass over the graph to check if
//     there are any objects that might not escape (if not, we stop here) and to
//     mark objects that definitely escape as escaping so that
//     `CandidateAnalyzer` doesn't both tracking them from the start.
//
//   * `CandidateAnalyzer` looks at the graph, computes which objects are
//     escaping, and decides which objects to elide. It also computes the value
//     of every field of elided objects at a given point of the program.
//
//   * `Elider` actually removes the objects from the graph and update the nodes
//     that reference them (in particular Stores and Loads, since those objects
//     are guaranteed to not escape the current function).
//
//
// More implementation details & choices can be found in the design doc (linked
// at the top of the file).

/// A candidate starts with status CanMaybeElide. If we ever find out that it's
/// not possible to elide it, it will switch to state CannotElide.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CandidateStatus {
    CanMaybeElide,
    CannotElide,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectField {
    pub base: *mut InlinedAllocation,
    pub offset: i32,
}

impl ObjectField {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.base == other.base && self.offset == other.offset }
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, mem: *const ObjectField) -> MixingHashState {
    HashStateBase::combine_with_value_inlined_allocation(h, (*mem).base, &raw const (*mem).offset)
}

impl AbslHashValue<ObjectField> for MixingHashState {
    #[inline(always)]
    unsafe fn absl_hash_value(h: Self, mem: *const ObjectField) -> Self { absl_hash_value(h, mem) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisData {
    pub graph: *mut Graph,
    pub compilation_info: *mut MaglevCompilationInfo,
    pub zone: *mut Zone,
    pub broker: *mut JSHeapBroker,
    pub tracer: Tracer,
    pub candidates: ZoneAbslFlatHashMapCandidateStatus,
    pub field_values: SnapshotTableObjectField,
    /// Number of predecessor snapshots that were merged to create the current
    /// snapshot. This is the predecessor count of the current block, except when
    /// visiting a loop header for the 1st time, where the backedge predecessor
    /// hasn't been visited yet and thus has no snapshot.
    pub merged_predecessor_count: i32,
    pub snapshots: ZoneAbslFlatHashMapSnapshotTableSnapshot,
    pub keys_mappings: ZoneAbslFlatHashMapKey,
    /// In order to handle exception handlers (which have no explicit predecessors
    /// in Maglev), we would need to compute the state from the predecessors, but
    /// predecessors are not available. For now, we just don't do any escape
    /// analysis if the graph has an exception handler.
    /// TODO(dmercadier): while iterating the graph, we could record exception
    /// handlers predecessors in a side table fairly easily.
    pub has_exception_handler: bool,
    /// When the CandidateAnalyzer encounters a LoadTaggedField, it must resolve it
    /// right away, rather than resolving it once its users are visited, so that if
    /// we have a store in between the load and its users, users still see the
    /// right value (cf escape-analysis-regress-531021852-1.js for an example).
    pub loaded_values: ZoneAbslFlatHashMapValueNodePtrLoadTaggedField,
    /// If there is a key `alloc1` with values `{ alloc2, alloc3 }`, then it means
    /// that if `alloc1` cannot be elided, then neither can `alloc2` and `alloc3`.
    pub alloc_dependencies: ZoneUnorderedMapInlinedAllocation,
    /// {new_phis} is a map from BasicBlock to the new phis that need to be
    /// inserted in this basic block. It's populated by CandidateAnalyzer, but phis
    /// are only inserted later by the Elider. {new_phis} also stores the Key so
    /// that fix_loop_phis can find out the backedge value for the new phis.
    pub new_phis: ZoneAbslFlatHashMapPhiPtrPairZoneVectorPtr,
    pub loop_stack: ZoneVector<EscapeAnalysisDataLoopHeader>,
    pub alloc_definition_loop: ZoneAbslFlatHashMapBasicBlockInlinedAllocation,
}

impl EscapeAnalysisData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapBasicBlockInlinedAllocation::destroy(&raw mut (*this).alloc_definition_loop);
        ZoneAbslFlatHashMapPhiPtrPairZoneVectorPtr::destroy(&raw mut (*this).new_phis);
        ZoneUnorderedMapInlinedAllocation::destroy(&raw mut (*this).alloc_dependencies);
        ZoneAbslFlatHashMapValueNodePtrLoadTaggedField::destroy(&raw mut (*this).loaded_values);
        ZoneAbslFlatHashMapKey::destroy(&raw mut (*this).keys_mappings);
        ZoneAbslFlatHashMapSnapshotTableSnapshot::destroy(&raw mut (*this).snapshots);
        SnapshotTableObjectField::destroy::<16, 16>(&raw mut (*this).field_values);
        ZoneAbslFlatHashMapCandidateStatus::destroy(&raw mut (*this).candidates);
        Tracer::destroy(&raw mut (*this).tracer);
    }
}

/// When an object gets marked as escaped inside of a loop, this loop needs to
/// be revisited, as well as the outer loops. Unless the object was defined
/// inside of the current loop: in that case it wouldn't have any loop phi and
/// thus marking it as escaping won't invalidate anything that was computed
/// earlier. Here is how we track which loops need to be revisited during the
/// analysis phase:
///
///   1. When we enter a loop, we push it to {loop_stack}.
///
///   2. When we encounter an InlinedAllocation, we look in {loop_stack} what
///      the current loop is, and we record it in {alloc_definition_loop}.
///
///   3. When we escape an InlinedAllocation, we set the
///      `has_escaped_candidate` field of all loops in {loop_stack} to true,
///      until we reach its defining loop (which won't need revisit).
///
///   4. When we reach a loop backedge, we pop it from {loop_stack} and check
///      if it needs revisit based on its `has_escaped_candidate` field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisDataLoopHeader {
    pub header: *mut BasicBlock,
    pub has_escaped_candidate: bool,
}

impl EscapeAnalysisData {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut Graph,
        compilation_info: *mut MaglevCompilationInfo,
        phase_zone: *mut Zone,
    ) {
        (*this).graph = graph;
        (*this).compilation_info = compilation_info;
        (*this).zone = phase_zone;
        (*this).broker = MaglevCompilationInfo::broker(compilation_info);
        Tracer::construct(&raw mut (*this).tracer, compilation_info);
        ZoneAbslFlatHashMapCandidateStatus::construct(&raw mut (*this).candidates, phase_zone, 0);
        SnapshotTableObjectField::construct(&raw mut (*this).field_values, phase_zone);
        (*this).merged_predecessor_count = 0;
        ZoneAbslFlatHashMapSnapshotTableSnapshot::construct(&raw mut (*this).snapshots, phase_zone, 0);
        ZoneAbslFlatHashMapKey::construct(&raw mut (*this).keys_mappings, phase_zone, 0);
        (*this).has_exception_handler = false;
        ZoneAbslFlatHashMapValueNodePtrLoadTaggedField::construct(&raw mut (*this).loaded_values, phase_zone, 0);
        ZoneUnorderedMapInlinedAllocation::construct(&raw mut (*this).alloc_dependencies, phase_zone, 0);
        ZoneAbslFlatHashMapPhiPtrPairZoneVectorPtr::construct(&raw mut (*this).new_phis, phase_zone, 0);
        (*this).loop_stack = ZoneVector::<EscapeAnalysisDataLoopHeader>::new(phase_zone);
        ZoneAbslFlatHashMapBasicBlockInlinedAllocation::construct(
            &raw mut (*this).alloc_definition_loop,
            phase_zone,
            0,
        );
        // We initialize {loop_stack} with a dummy entry so that we don't need
        // special cases when checking if an object is defined within a loop or not.
        ZoneVector::<EscapeAnalysisDataLoopHeader>::push_back_move(
            &raw mut (*this).loop_stack,
            &mut EscapeAnalysisDataLoopHeader {
                header: std::ptr::null_mut::<BasicBlock>(),
                has_escaped_candidate: false,
            },
        );
    }

    #[inline]
    pub unsafe fn labeller(this: *mut Self) -> *mut MaglevGraphLabeller {
        MaglevCompilationInfo::graph_labeller((*this).compilation_info)
    }

    #[inline]
    pub unsafe fn resolve_base(this: *mut Self, input: Input, predecessor_index: i32) -> *mut ValueNode {
        Self::resolve_base_value_node(this, input.node(), predecessor_index)
    }

    #[inline]
    pub unsafe fn resolve_load_base(
        this: *mut Self,
        base_input: Input,
        offset: i32,
        fallback: *mut ValueNode,
        predecessor_index: i32,
    ) -> *mut ValueNode {
        Self::resolve_load_base_value_node(this, base_input.node(), offset, fallback, predecessor_index)
    }

    #[inline]
    pub unsafe fn has_map_for(this: *mut Self, alloc_: *mut InlinedAllocation) -> bool {
        let addr = ObjectField { base: alloc_, offset: 0 };
        let key = Self::try_get_key_for(this, addr);
        !Self::get_field_value(this, key).is_null()
    }

    /// Reads the value of a field, unwrapping any Identity nodes.
    ///
    /// Identity nodes can appear here because LoadFloat64 and
    /// LoadFixedDoubleArrayElement are not eagerly resolved during the
    /// CandidateAnalyzer phase (unlike LoadTaggedField) and are instead
    /// overwritten with Identity by the Elider. When an elided object's field
    /// stores the result of such a load, its field_values entry holds the raw
    /// load node, which turns into an Identity when the load is elided.
    ///
    /// Note: An alternative approach of eagerly resolving LoadFloat64 and
    /// LoadFixedDoubleArrayElement in CandidateAnalyzer (similar to
    /// LoadTaggedField) was explored in https://crrev.com/c/8287966, but
    /// unwrapping identities here is significantly simpler and avoids having to
    /// track additional load opcodes in loaded_values.
    #[inline]
    pub unsafe fn get_field_value(this: *mut Self, key: SnapshotTableKeyObjectField) -> *mut ValueNode {
        let value = *SnapshotTableObjectField::get_2(&raw const (*this).field_values, key);
        if !value.is_null() { ValueNode::unwrap_identities(value) } else { std::ptr::null_mut::<ValueNode>() }
    }

    #[inline]
    pub unsafe fn get_predecessor_field_value(
        this: *mut Self,
        key: SnapshotTableKeyObjectField,
        predecessor_index: i32,
    ) -> *mut ValueNode {
        let value =
            *SnapshotTableObjectField::get_predecessor_value_2(&raw mut (*this).field_values, key, predecessor_index);
        if !value.is_null() { ValueNode::unwrap_identities(value) } else { std::ptr::null_mut::<ValueNode>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysis {
    pub data: EscapeAnalysisData,
    pub tracer: Tracer,
}

impl EscapeAnalysis {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Tracer::destroy(&raw mut (*this).tracer);
        EscapeAnalysisData::destroy(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        graph: *mut Graph,
        compilation_info: *mut MaglevCompilationInfo,
        phase_zone: *mut Zone,
    ) {
        EscapeAnalysisData::construct(&raw mut (*this).data, graph, compilation_info, phase_zone);
        Tracer::construct(&raw mut (*this).tracer, compilation_info);
    }
}

impl rt::Destroy for EscapeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysis) { EscapeAnalysis::destroy(this) }
}

impl EscapeAnalysisData {
    pub unsafe fn get(this: *mut Self, base: *mut InlinedAllocation, offset: i32) -> *mut ValueNode {
        let addr = ObjectField { base, offset };
        let key = Self::try_get_key_for(this, addr);
        Self::get_field_value(this, key)
    }

    pub unsafe fn get_or_create_key(
        this: *mut Self,
        base: *mut InlinedAllocation,
        offset: i32,
    ) -> SnapshotTableKeyObjectField {
        let addr = ObjectField { base, offset };
        let it = RawHashSetObjectField::find::<
            ObjectField,
            map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).keys_mappings.base.base.base, &raw const addr);
        if ne_4::<
            FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
            Hash<ObjectField>,
            equal_to<ObjectField>,
            pair<ObjectField, SnapshotTableKeyObjectField>,
            map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
        >(
            &raw const it,
            &RawHashSetObjectField::end::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>(
                &raw mut (*this).keys_mappings.base.base.base,
            ),
        ) {
            (*RawHashSetIteratorObjectField::arrow(&raw const it)).second
        } else {
            let key = SnapshotTableObjectField::new_key_with_initial_value::<16>(
                &raw mut (*this).field_values,
                addr,
                std::ptr::null_mut::<ValueNode>(),
            );
            RawHashSetObjectField::insert_move(
                &raw mut (*this).keys_mappings.base.base.base,
                &mut pair::<ObjectField, SnapshotTableKeyObjectField>::with_u1(addr, key),
            );
            key
        }
    }

    pub unsafe fn get_maps(ret: *mut SmallVector<MapRef, 8>, this: *mut Self, alloc_: *mut InlinedAllocation) {
        let map_node = Self::get(this, alloc_, offset_of!(HeapObject, map) as i32);
        rt::object!(seen = ZoneAbslFlatHashSetValueNode::construct((*this).zone, 0));
        <SmallVector<MapRef, 8>>::construct_3(ret);
        let _maps = rt::guard(ret);
        rt::object!(SmallVector<*mut ValueNode, 8>, worklist = <SmallVector<*mut ValueNode, 8>>::construct_3());
        let maybe_push = GetMapsClosure { seen, worklist };
        GetMapsClosure::call(&raw const maybe_push, map_node);
        while !<SmallVector<*mut ValueNode, 8>>::empty(worklist) {
            let curr = *<SmallVector<*mut ValueNode, 8>>::back(worklist);
            <SmallVector<*mut ValueNode, 8>>::pop_back(worklist, 1);
            let maybe_constant = ValueNode::try_get_constant(curr, (*this).broker);
            if maybe_constant.has_value() {
                <SmallVector<MapRef, 8>>::push_back(
                    ret,
                    ObjectRef::as_map(
                        ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut maybe_constant.arrow()) as *const ObjectRef
                    ),
                );
            } else {
                let mut range = NodeBase::inputs(&raw mut (*curr).base.base);
                let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
                let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
                while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
                    let input = begin.deref::<Input, 0>();
                    GetMapsClosure::call(&raw const maybe_push, input.node());
                    transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
                }
            }
        }
        // TODO(dmercadier): It could be worth to remove duplicates from {maps} (which
        // can happen for instance in a 3-way merge when 2 of the 3 predecessors have
        // the same value for a map).
        core::mem::forget(_maps);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetMapsClosure {
    pub seen: *mut ZoneAbslFlatHashSetValueNode,
    pub worklist: *mut SmallVector<*mut ValueNode, 8>,
}

impl GetMapsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode) {
        // Phis could be self-referencing / mutually recursive, so we need to avoid
        // infinite loops that could be caused by visiting multiple times the same
        // node.
        if RawHashSetValueNodePtrZoneAllocator::contains::<
            *mut ValueNode,
            *mut ValueNode,
            FlatHashSetPolicy<*mut ValueNode>,
        >(&raw const (*(*this).seen).base.base, &raw const node)
        {
            return;
        }
        RawHashSetValueNodePtrZoneAllocator::insert_value(&raw mut (*(*this).seen).base.base, &raw const node);
        <SmallVector<*mut ValueNode, 8>>::push_back((*this).worklist, node);
    }
}

impl EscapeAnalysisData {
    pub unsafe fn resolve_base_value_node(
        this: *mut Self,
        node: *mut ValueNode,
        predecessor_index: i32,
    ) -> *mut ValueNode {
        match NodeBase::opcode(&raw const (*node).base.base) {
            Opcode::LoadTaggedField => {
                let load = NodeBase::cast::<LoadTaggedField>(&raw mut (*node).base.base);
                let it = RawHashSetLoadTaggedField::find::<
                    *mut LoadTaggedField,
                    map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
                    FlatHashMapPolicyBase,
                >(&raw mut (*this).loaded_values.base.base.base, &raw const load);
                if ne_4::<
                    FlatHashMapPolicy<*mut LoadTaggedField, *mut ValueNode>,
                    HashEqHash<*mut LoadTaggedField>,
                    HashEqEq<*mut LoadTaggedField>,
                    pair<*mut LoadTaggedField, *mut ValueNode>,
                    map_slot_type<*mut LoadTaggedField, *mut ValueNode>,
                >(
                    &raw const it,
                    &RawHashSetLoadTaggedField::end::<map_slot_type<*mut LoadTaggedField, *mut ValueNode>>(
                        &raw mut (*this).loaded_values.base.base.base,
                    ),
                ) {
                    return (*RawHashSetIteratorLoadTaggedField::arrow(&raw const it)).second;
                }
                Self::resolve_load_base_value_node(
                    this,
                    LoadTaggedField::value_input(load).node(),
                    LoadTaggedField::offset(load),
                    load as *mut ValueNode,
                    predecessor_index,
                )
            }
            Opcode::Identity => {
                Self::resolve_base(this, NodeBase::input(&raw mut (*node).base.base, 0), predecessor_index)
            }
            _ => node,
        }
    }

    pub unsafe fn resolve_load_base_value_node(
        this: *mut Self,
        base: *mut ValueNode,
        offset: i32,
        fallback: *mut ValueNode,
        predecessor_index: i32,
    ) -> *mut ValueNode {
        let alloc_ = Self::try_get_candidate_inlined_allocation(this, base, predecessor_index);
        if !alloc_.is_null() {
            let addr = ObjectField { base: alloc_, offset };
            let key = Self::try_get_key_for(this, addr);
            if !key.valid() {
                // {alloc} is a valid candidate, but somehow it doesn't have a value for
                // field {offset}. This can happen 1) in unreachable code (because for
                // instance one branch underwent a transition and another doesn't, in
                // which case a map checks should prevent the current node from being
                // reached, but it wasn't folded away for some reason), and 2) possibly in
                // loops (where this would be unreachable in the 1st iteration, but a
                // transition later down the loop body would make this accessible in
                // subsequent iterations). For now, we just mark {alloc} as escaping when
                // this happens.
                // TODO(dmercadier): Avoid marking {alloc} as escaping somehow.
                Self::mark_as_escaped(this, alloc_);
                return fallback;
            }
            let val: *mut ValueNode = if predecessor_index == -1 {
                Self::get_field_value(this, key)
            } else {
                Self::get_predecessor_field_value(this, key, predecessor_index)
            };
            if val.is_null() {
                // The key is valid, but the value is nullptr (e.g. because it is
                // uninitialized on this path, or merged to nullptr due to predecessor
                // mismatch). For now, we also just mark {alloc} as escaping when this
                // happens.
                // TODO(dmercadier): We should also avoid marking {alloc} as escaping
                // here. We could insert a special marker in the graph and in the Elider
                // mark this branch as Unreachable.
                Self::mark_as_escaped(this, alloc_);
                return fallback;
            }
            return val;
        }
        fallback
    }

    pub unsafe fn try_get_key_for(this: *mut Self, addr: ObjectField) -> SnapshotTableKeyObjectField {
        let key_it = RawHashSetObjectField::find::<
            ObjectField,
            map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
            FlatHashMapPolicyBase,
        >(&raw mut (*this).keys_mappings.base.base.base, &raw const addr);
        if ne_4::<
            FlatHashMapPolicy<ObjectField, SnapshotTableKeyObjectField>,
            Hash<ObjectField>,
            equal_to<ObjectField>,
            pair<ObjectField, SnapshotTableKeyObjectField>,
            map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
        >(
            &raw const key_it,
            &RawHashSetObjectField::end::<map_slot_type<ObjectField, SnapshotTableKeyObjectField>>(
                &raw mut (*this).keys_mappings.base.base.base,
            ),
        ) {
            return (*RawHashSetIteratorObjectField::arrow(&raw const key_it)).second;
        }
        SnapshotTableKeyObjectField::new()
    }

    pub unsafe fn try_get_candidate_inlined_allocation(
        this: *mut Self,
        mut node: *mut ValueNode,
        predecessor_index: i32,
    ) -> *mut InlinedAllocation {
        node = Self::resolve_base_value_node(this, node, predecessor_index);
        let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
            &raw mut (*node).base.base,
        );
        if !alloc_.is_null() {
            if RawHashSetInlinedAllocationCandidateStatus::contains::<
                *mut InlinedAllocation,
                map_slot_type<*mut InlinedAllocation, CandidateStatus>,
                FlatHashMapPolicyBase,
            >(&raw const (*this).candidates.base.base.base, &raw const alloc_)
                && !matches!(
                    *RawHashMapInlinedAllocationCandidateStatus::at::<*mut InlinedAllocation>(
                        &raw mut (*this).candidates.base.base,
                        &raw const alloc_
                    ),
                    CandidateStatus::CannotElide
                )
            {
                return alloc_;
            }
        }
        std::ptr::null_mut::<InlinedAllocation>()
    }

    /// {value} is being stored into {base}. As a result, if {base} is not
    /// escaped, then {value} cannot be escaped either.
    pub unsafe fn record_dependent_allocation(
        this: *mut Self,
        base: *mut InlinedAllocation,
        value: *mut InlinedAllocation,
    ) {
        if !(RawHashSetInlinedAllocationCandidateStatus::contains::<
            *mut InlinedAllocation,
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).candidates.base.base.base, &raw const base)
            && !matches!(
                *RawHashMapInlinedAllocationCandidateStatus::at::<*mut InlinedAllocation>(
                    &raw mut (*this).candidates.base.base,
                    &raw const base
                ),
                CandidateStatus::CannotElide
            ))
        {
            Self::mark_as_escaped(this, value);
            return;
        }
        if !UnorderedMapInlinedAllocation::contains(&raw const (*this).alloc_dependencies.base, &raw const base) {
            let a = Zone::make_ptr_zone_unordered_set::<InlinedAllocation>((*this).zone, (*this).zone, 0);
            UnorderedMapInlinedAllocation::insert(
                &raw mut (*this).alloc_dependencies.base,
                &mut pair::<*mut InlinedAllocation, *mut ZoneUnorderedSetInlinedAllocation>::with_u1(base, a),
            );
        }
        UnorderedSetInlinedAllocation::insert_x(
            *UnorderedMapInlinedAllocation::at(&raw mut (*this).alloc_dependencies.base, &raw const base)
                as *mut UnorderedSetInlinedAllocation,
            &raw const value,
        );
    }

    pub unsafe fn mark_as_escaped_if_candidate(this: *mut Self, node: *mut ValueNode, predecessor_index: i32) {
        let alloc_ = Self::try_get_candidate_inlined_allocation(this, node, predecessor_index);
        if !alloc_.is_null() {
            Self::mark_as_escaped(this, alloc_);
        }
    }

    pub unsafe fn mark_as_escaped(this: *mut Self, alloc_: *mut InlinedAllocation) {
        if Self::has_escaped(this, alloc_) {
            return;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<13>(
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<19>(
                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                            rt::literal(b"Marking candidate:\0"),
                        ),
                        MaglevGraphLabeller::node_id(
                            Self::labeller(this),
                            &raw const (*alloc_).base.base.base.base.base.base,
                        ),
                    ),
                    rt::literal(b" as escaping\0"),
                );
            }
        }
        if !(InlinedAllocation::has_been_analysed(alloc_) && InlinedAllocation::has_escaped(alloc_)) {
            InlinedAllocation::set_escaped(alloc_);
        }
        *RawHashMapInlinedAllocationCandidateStatus::at::<*mut InlinedAllocation>(
            &raw mut (*this).candidates.base.base,
            &raw const alloc_,
        ) = CandidateStatus::CannotElide;
        // Trigger revisits
        let defining_loop = *RawHashMapInlinedAllocationBasicBlock::at::<*mut InlinedAllocation>(
            &raw mut (*this).alloc_definition_loop.base.base,
            &raw const alloc_,
        );
        let range = reversed::<
            *mut ZoneVector<EscapeAnalysisDataLoopHeader>,
            reverse_iterator<*mut EscapeAnalysisDataLoopHeader>,
            ZoneVector<EscapeAnalysisDataLoopHeader>,
        >(&raw mut (*this).loop_stack);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<EscapeAnalysisDataLoopHeader>(begin, end) {
            let loop_ = begin.deref();
            if (*loop_).header == defining_loop {
                break;
            }
            (*loop_).has_escaped_candidate = true;
            reverse_iterator::<*mut EscapeAnalysisDataLoopHeader>::inc_3(&raw mut begin);
        }
        if UnorderedMapInlinedAllocation::contains(&raw const (*this).alloc_dependencies.base, &raw const alloc_) {
            let range_2 =
                *UnorderedMapInlinedAllocation::at(&raw mut (*this).alloc_dependencies.base, &raw const alloc_);
            let mut begin_2 = UnorderedSetInlinedAllocation::begin(range_2 as *mut UnorderedSetInlinedAllocation);
            let end_2 = UnorderedSetInlinedAllocation::end(range_2 as *mut UnorderedSetInlinedAllocation);
            while ne_hash_const_iterator::<*mut InlinedAllocation, *mut InlinedAllocation>(begin_2, end_2) {
                let other = *begin_2.deref();
                if RawHashSetInlinedAllocationCandidateStatus::contains::<
                    *mut InlinedAllocation,
                    map_slot_type<*mut InlinedAllocation, CandidateStatus>,
                    FlatHashMapPolicyBase,
                >(&raw const (*this).candidates.base.base.base, &raw const other)
                    && !matches!(
                        *RawHashMapInlinedAllocationCandidateStatus::at::<*mut InlinedAllocation>(
                            &raw mut (*this).candidates.base.base,
                            &raw const other
                        ),
                        CandidateStatus::CannotElide
                    )
                {
                    Self::mark_as_escaped(this, other);
                }
                HashConstIteratorInlinedAllocation::inc(&raw mut begin_2);
            }
        }
    }

    pub unsafe fn has_escaped(this: *mut Self, alloc_: *mut InlinedAllocation) -> bool {
        matches!(
            *RawHashMapInlinedAllocationCandidateStatus::at::<*mut InlinedAllocation>(
                &raw mut (*this).candidates.base.base,
                &raw const alloc_
            ),
            CandidateStatus::CannotElide
        )
    }
}

pub unsafe fn update_virtual_objects(deopt_frame: *mut DeoptFrame, virtual_objects: *mut VirtualObjectList) {
    if matches!(DeoptFrame::type_(deopt_frame), FrameType::InterpretedFrame) {
        InterpretedDeoptFrame::set_last_virtual_object(
            DeoptFrame::as_interpreted_mut(deopt_frame),
            (*virtual_objects).head(),
        );
        return;
    }
    update_virtual_objects(DeoptFrame::parent(deopt_frame), virtual_objects);
}

pub unsafe fn add_uses_to_inputs(vobj: *mut VirtualObject, vobj_map: *const UnorderedMapVirtualObjectValueNode) {
    // Because VirtualObjects could be recursive (or mutually recursive), we use
    // {seen} to prevent infinite loop while visiting inputs of VirtualObjects.

    // TODO(dmercadier): Use Zone structures for {seen} and {worklist} and
    // allocate them in a way that the memory can be reused every time we call
    // add_uses_to_inputs (eg, make this function a member of EscapeAnalysisData and
    // make {seen} and {worklist} members there as well).
    rt::scoped!(FlatHashSetVirtualObject, seen = FlatHashSetVirtualObject::new());
    rt::scoped!(VectorVirtualObject_2, worklist = VectorVirtualObject_2::new());
    VectorVirtualObject_2::push_back(&raw mut worklist, vobj);
    while !VectorVirtualObject_2::empty(&raw const worklist) {
        let curr = *VectorVirtualObject_2::back(&raw mut worklist);
        VectorVirtualObject_2::pop_back(&raw mut worklist);
        if raw_hash_set::<FlatHashSetPolicy<*mut VirtualObject>>::contains::<
            *mut VirtualObject,
            *mut VirtualObject,
            (),
            (),
            HashEqHash<*mut VirtualObject>,
        >(&raw const seen.base, &raw const curr)
        {
            continue;
        }
        raw_hash_set::<FlatHashSetPolicy<*mut VirtualObject>>::insert_2(&raw mut seen.base, curr);
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(curr) {
            let input = VirtualObject::get_by_index(curr, i as u32);
            ValueNode::add_use(input);
            let alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (*input).base.base,
            );
            if !alloc_.is_null() {
                let it =
                    UnorderedMapVirtualObjectValueNode::find_const(vobj_map, &&raw mut (*alloc_).base.base.base.base);
                if !eq_hash_const_iterator::<*mut ValueNode, *mut VirtualObject>(
                    it,
                    UnorderedMapVirtualObjectValueNode::end_const(vobj_map),
                ) {
                    VectorVirtualObject_2::push_back(&raw mut worklist, (*it.arrow()).second);
                }
            }
            i += 1;
        }
    }
}

pub unsafe fn get_updated_value_and_add_deopt_use(
    value: *mut ValueNode,
    vobj_map: *const UnorderedMapVirtualObjectValueNode,
    data: *mut EscapeAnalysisData,
) -> *mut ValueNode {
    let resolved = EscapeAnalysisData::resolve_base_value_node(data, value, -1);
    // We didn't increment use-count when cloning the DeoptFrame (because the
    // VirtualObjects weren't ready yet), so we need to do it now.
    // TODO(dmercadier): we can't decrement use-count of the original DeoptFrame
    // because it could be cloned multiple times, which would lead to wrongly
    // decrementing multiple times. Figure out a way to get accurate use-counts
    // after escape analysis.
    ValueNode::add_use(resolved);
    // If {resolved} is a VirtualObject, we need to add uses to its inputs.
    let it = UnorderedMapVirtualObjectValueNode::find_const(vobj_map, &raw const resolved);
    if !eq_hash_const_iterator::<*mut ValueNode, *mut VirtualObject>(
        it,
        UnorderedMapVirtualObjectValueNode::end_const(vobj_map),
    ) {
        add_uses_to_inputs((*it.arrow()).second, vobj_map);
    }
    resolved
}

pub unsafe fn update_interpreted_frame(
    frame: *mut InterpretedDeoptFrame,
    vobj_map: *const UnorderedMapVirtualObjectValueNode,
    data: *mut EscapeAnalysisData,
) {
    *InterpretedDeoptFrame::closure(frame) =
        get_updated_value_and_add_deopt_use(*InterpretedDeoptFrame::closure(frame), vobj_map, data);
    CompactInterpreterFrameState::for_each_value_const_2::<UpdateInterpretedFrameClosure>(
        InterpretedDeoptFrame::frame_state(frame),
        InterpretedDeoptFrame::unit(frame),
        &mut UpdateInterpretedFrameClosure { vobj_map, data },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateInterpretedFrameClosure {
    pub vobj_map: *const UnorderedMapVirtualObjectValueNode,
    pub data: *mut EscapeAnalysisData,
}

impl UpdateInterpretedFrameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut *mut ValueNode, owner: Register) {
        *value = get_updated_value_and_add_deopt_use(*value, (*this).vobj_map, (*this).data);
    }
}

impl Call<*mut ValueNode> for UpdateInterpretedFrameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *mut *mut ValueNode, owner: Register) {
        UpdateInterpretedFrameClosure::call(this, value, owner)
    }
}

pub unsafe fn update_inlined_arguments_frame(
    frame: *mut InlinedArgumentsDeoptFrame,
    vobj_map: *const UnorderedMapVirtualObjectValueNode,
    data: *mut EscapeAnalysisData,
) {
    *InlinedArgumentsDeoptFrame::closure(frame) =
        get_updated_value_and_add_deopt_use(*InlinedArgumentsDeoptFrame::closure(frame), vobj_map, data);
    let range = InlinedArgumentsDeoptFrame::arguments(frame);
    for value in rt::each(range.begin(), range.end()) {
        *value = get_updated_value_and_add_deopt_use(*value, vobj_map, data);
    }
}

pub unsafe fn update_construct_invoke_stub_frame(
    frame: *mut ConstructInvokeStubDeoptFrame,
    vobj_map: *const UnorderedMapVirtualObjectValueNode,
    data: *mut EscapeAnalysisData,
) {
    // Note that while the receiver cannot be elided, it could still be a
    // LoadTaggedField from an elided base, in which case it still need to be
    // updated to bypass the load.
    *ConstructInvokeStubDeoptFrame::receiver(frame) =
        get_updated_value_and_add_deopt_use(*ConstructInvokeStubDeoptFrame::receiver(frame), vobj_map, data);
    *ConstructInvokeStubDeoptFrame::context(frame) =
        get_updated_value_and_add_deopt_use(*ConstructInvokeStubDeoptFrame::context(frame), vobj_map, data);
}

pub unsafe fn update_builtin_continuation_frame(
    frame: *mut BuiltinContinuationDeoptFrame,
    vobj_map: *const UnorderedMapVirtualObjectValueNode,
    data: *mut EscapeAnalysisData,
) {
    *BuiltinContinuationDeoptFrame::context(frame) =
        get_updated_value_and_add_deopt_use(*BuiltinContinuationDeoptFrame::context(frame), vobj_map, data);
    let range = BuiltinContinuationDeoptFrame::parameters(frame);
    for value in rt::each(range.begin(), range.end()) {
        *value = get_updated_value_and_add_deopt_use(*value, vobj_map, data);
    }
}

/// TODO(dmercadier): update_frame_state could probably reuse
/// DeoptInfoVisitor::visit_single_frame.
pub unsafe fn update_frame_state(
    frame_state: *mut DeoptFrame,
    vobj_map: *const UnorderedMapVirtualObjectValueNode,
    data: *mut EscapeAnalysisData,
) {
    if !DeoptFrame::parent(frame_state).is_null() {
        update_frame_state(DeoptFrame::parent(frame_state), vobj_map, data);
    }
    match DeoptFrame::type_(frame_state) {
        FrameType::InterpretedFrame => {
            update_interpreted_frame(DeoptFrame::as_interpreted_mut(frame_state), vobj_map, data);
        }
        FrameType::InlinedArgumentsFrame => {
            update_inlined_arguments_frame(DeoptFrame::as_inlined_arguments_mut(frame_state), vobj_map, data);
        }
        FrameType::ConstructInvokeStubFrame => {
            update_construct_invoke_stub_frame(DeoptFrame::as_construct_stub_mut(frame_state), vobj_map, data);
        }
        FrameType::BuiltinContinuationFrame => {
            update_builtin_continuation_frame(DeoptFrame::as_builtin_continuation_mut(frame_state), vobj_map, data);
        }
    }
}

pub unsafe fn clone_compact_interpreter_frame_state(
    mut input_frame_state: *const CompactInterpreterFrameState,
    info: *const MaglevCompilationUnit,
    zone: *mut Zone,
) -> *mut CompactInterpreterFrameState {
    let new_frame_state = Zone::make::<CompactInterpreterFrameState>(
        zone,
        CompactInterpreterFrameState::new(info, CompactInterpreterFrameState::liveness(input_frame_state)),
    );
    CompactInterpreterFrameState::for_each_value::<CloneCompactInterpreterFrameStateClosure>(
        new_frame_state,
        info,
        &mut CloneCompactInterpreterFrameStateClosure { input_frame_state: &raw mut input_frame_state, info },
    );
    new_frame_state
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneCompactInterpreterFrameStateClosure {
    pub input_frame_state: *mut *const CompactInterpreterFrameState,
    pub info: *const MaglevCompilationUnit,
}

impl CloneCompactInterpreterFrameStateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        *entry = CompactInterpreterFrameState::get_value_of(*(*this).input_frame_state, reg, (*this).info);
    }
}

impl maglev_interpreter_frame_state::Call for CloneCompactInterpreterFrameStateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, entry: *mut *mut ValueNode, reg: Register) {
        CloneCompactInterpreterFrameStateClosure::call(this, entry, reg)
    }
}

pub unsafe fn clone_interpreted_frame(
    input_frame: *const InterpretedDeoptFrame,
    parent: *mut DeoptFrame,
    zone: *mut Zone,
) -> *mut InterpretedDeoptFrame {
    let frame_state = clone_compact_interpreter_frame_state(
        InterpretedDeoptFrame::frame_state(input_frame),
        InterpretedDeoptFrame::unit(input_frame),
        zone,
    );
    Zone::make_interpreted_deopt_frame(
        zone,
        InterpretedDeoptFrame::unit(input_frame),
        frame_state,
        InterpretedDeoptFrame::closure_const(input_frame),
        InterpretedDeoptFrame::last_virtual_object(input_frame),
        InterpretedDeoptFrame::bytecode_position(input_frame),
        InterpretedDeoptFrame::source_position(input_frame),
        parent,
    )
}

pub unsafe fn clone_inlined_arguments_frame(
    input_frame: *const InlinedArgumentsDeoptFrame,
    parent: *mut DeoptFrame,
    zone: *mut Zone,
) -> *mut InlinedArgumentsDeoptFrame {
    Zone::make_inlined_arguments_deopt_frame(
        zone,
        InlinedArgumentsDeoptFrame::unit(input_frame),
        InlinedArgumentsDeoptFrame::bytecode_position(input_frame),
        InlinedArgumentsDeoptFrame::closure_const(input_frame),
        Zone::clone_vector::<*mut ValueNode>(zone, InlinedArgumentsDeoptFrame::arguments(input_frame)),
        parent,
    )
}

pub unsafe fn clone_construct_invoke_stub_frame(
    input_frame: *const ConstructInvokeStubDeoptFrame,
    parent: *mut DeoptFrame,
    zone: *mut Zone,
) -> *mut ConstructInvokeStubDeoptFrame {
    Zone::make_construct_invoke_stub_deopt_frame(
        zone,
        ConstructInvokeStubDeoptFrame::unit(input_frame),
        ConstructInvokeStubDeoptFrame::source_position(input_frame),
        ConstructInvokeStubDeoptFrame::receiver_const(input_frame),
        ConstructInvokeStubDeoptFrame::context_const(input_frame),
        parent,
    )
}

pub unsafe fn clone_builtin_continuation_frame(
    input_frame: *const BuiltinContinuationDeoptFrame,
    parent: *mut DeoptFrame,
    zone: *mut Zone,
) -> *mut BuiltinContinuationDeoptFrame {
    let p = BuiltinContinuationDeoptFrame::builtin_id(input_frame);
    let a = Zone::clone_vector::<*mut ValueNode>(zone, BuiltinContinuationDeoptFrame::parameters(input_frame));
    let a_2 = BuiltinContinuationDeoptFrame::context_const(input_frame);
    let a_3 = if BuiltinContinuationDeoptFrame::is_javascript(input_frame) {
        OptionalRef::<JSFunctionRef>::from_ref_js_function_ref(BuiltinContinuationDeoptFrame::javascript_target(
            input_frame,
        ))
    } else {
        OptionalRef::<JSFunctionRef>::new()
    };
    Zone::make_builtin_continuation_deopt_frame(zone, *p, a, a_2, a_3, parent)
}

/// TODO(dmercadier): share the frame cloning helpers with MaglevLoopPeeler
/// (which has clone_deopt_frame).
pub unsafe fn deep_clone(input_frame: *const DeoptFrame, zone: *mut Zone) -> *mut DeoptFrame {
    // TODO(dmercadier): we don't really need to clone all DeoptFrames: we just
    // need to clone the ones that have elided InlinedAllocation inputs.
    let mut parent: *mut DeoptFrame = std::ptr::null_mut::<DeoptFrame>();
    if !DeoptFrame::parent_const(input_frame).is_null() {
        parent = deep_clone(DeoptFrame::parent_const(input_frame), zone);
    }
    match DeoptFrame::type_(input_frame) {
        FrameType::InterpretedFrame => {
            clone_interpreted_frame(DeoptFrame::as_interpreted(input_frame), parent, zone) as *mut DeoptFrame
        }
        FrameType::InlinedArgumentsFrame => {
            clone_inlined_arguments_frame(DeoptFrame::as_inlined_arguments(input_frame), parent, zone)
                as *mut DeoptFrame
        }
        FrameType::ConstructInvokeStubFrame => {
            clone_construct_invoke_stub_frame(DeoptFrame::as_construct_stub(input_frame), parent, zone)
                as *mut DeoptFrame
        }
        FrameType::BuiltinContinuationFrame => {
            clone_builtin_continuation_frame(DeoptFrame::as_builtin_continuation(input_frame), parent, zone)
                as *mut DeoptFrame
        }
    }
}

impl EscapeAnalysis {
    pub unsafe fn run(graph: *mut Graph, compilation_info: *mut MaglevCompilationInfo, phase_zone: *mut Zone) {
        rt::object!(analyzer = Self::construct(graph, compilation_info, phase_zone));
        Self::analyze_candidates(analyzer);
        if !Self::has_elidable_candidates(analyzer) {
            rt::object!(tracer_ = Tracer::construct(compilation_info));
            if (*MaglevCompilationInfo::flags(Tracer::info(tracer_))).trace_escape_analysis
                && Tracer::is_enabled(tracer_)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), tracer_);
                    TraceLogger::shl_i8::<40>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"No potential candidate found, stopping.\0"),
                    );
                }
            }
            return;
        }
        Self::elide_candidates(analyzer);
    }
}

/// The AnalyzerPrePass is a simple straightword pass over the graph whose goal
/// is to:
///
///    1. Figure out whether any allocation is not guaranteed to escape. If we
///       find such an allocation, then EscapeAnalysis::analyze_candidates will
///       run the CandidateAnalyzer which will do more expensive state tracking
///       and loop fixpoints to figure precisely what can definitely be elided
///       and how.
///
///    2. Figure out which allocations are guaranteed to eventually escape. The
///       CandidateAnalyzer can then ignore them, thus saving memory (no need to
///       track their fields) and time (no need to revisit loops because of
///       them).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalyzerPrePass {
    pub data: *mut EscapeAnalysisData,
    pub tracer: Tracer,
}

impl AnalyzerPrePass {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tracer::destroy(&raw mut (*this).tracer); }
}

impl Destroy<(), (), (), 0, 0, 0> for AnalyzerPrePass {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AnalyzerPrePass::destroy(this) }
}

impl AnalyzerPrePass {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) {
        (*this).data = data;
        Tracer::construct(&raw mut (*this).tracer, (*data).compilation_info);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if BasicBlock::is_exception_handler_block(block) {
            (*(*this).data).has_exception_handler = true;
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        this: *mut Self,
        p1: *mut LoadTaggedField,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_map(this: *mut Self, p1: *mut AssumeMap, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        this: *mut Self,
        p1: *mut CheckMapsWithMigrationAndDeopt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(
        this: *mut Self,
        p1: *mut StoreInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps(this: *mut Self, p1: *mut CheckMaps, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, p1: *mut StoreMap, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        this: *mut Self,
        p1: *mut StoreFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        this: *mut Self,
        p1: *mut LoadFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        this: *mut Self,
        p1: *mut LoadFixedArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64(
        this: *mut Self,
        p1: *mut StoreFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        this: *mut Self,
        p1: *mut StoreTaggedFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        this: *mut Self,
        p1: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        this: *mut Self,
        p1: *mut StoreTaggedFieldNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        p1: *mut StoreFixedArrayElementNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        this: *mut Self,
        p1: *mut CheckMapsWithMigration,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        this: *mut Self,
        p1: *mut BranchIfReferenceEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_float64(
        this: *mut Self,
        p1: *mut LoadFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        p1: *mut StoreFixedArrayElementWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        this: *mut Self,
        mut node: *mut InlinedAllocation,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let inserted = RawHashMapInlinedAllocationCandidateStatus::try_emplace_ptr_ref::<CandidateStatus>(
            &raw mut (*(*this).data).candidates.base.base,
            &raw mut node,
            &mut CandidateStatus::CanMaybeElide,
        )
        .second;
        if !inserted {
            // If {node} is already recorded, it must be because it got marked as
            // CannotElide as the backedge of a loop phi (since otherwise we always
            // visit definitions before uses).
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        // Phis make their input escape but need a special overload in order to keep
        // the overloads in this class in sync with the CandidateAnalyzer and the
        // Elider (cf the HasSpecificProcess check).
        Self::process_node_node_base(this, &raw mut (*node).base.base, state)
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // Any operation that isn't whitelisted in NOT_ESCAPING_OPS is assumed to
        // make its inputs escape.
        let mut range = NodeBase::inputs(node as *mut NodeBase);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            let mut alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (*input.node()).base.base,
            );
            if !alloc_.is_null() {
                *RawHashMapInlinedAllocationCandidateStatus::index_ptr_ref(
                    &raw mut (*(*this).data).candidates.base.base,
                    &raw mut alloc_,
                ) = CandidateStatus::CannotElide;
                if !InlinedAllocation::has_been_analysed(alloc_) {
                    InlinedAllocation::set_escaped(alloc_);
                }
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // Any operation that isn't whitelisted in NOT_ESCAPING_OPS is assumed to
        // make its inputs escape.
        let mut range = NodeBase::inputs(node);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            let mut alloc_ = NodeBase::try_cast::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>(
                &raw mut (*input.node()).base.base,
            );
            if !alloc_.is_null() {
                *RawHashMapInlinedAllocationCandidateStatus::index_ptr_ref(
                    &raw mut (*(*this).data).candidates.base.base,
                    &raw mut alloc_,
                ) = CandidateStatus::CannotElide;
                if !InlinedAllocation::has_been_analysed(alloc_) {
                    InlinedAllocation::set_escaped(alloc_);
                }
            }
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        ProcessResult::Continue
    }
}

impl Construct<EscapeAnalysisData> for AnalyzerPrePass {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) { AnalyzerPrePass::construct(this, data) }
}

pub trait PreProcessBasicBlock: Sized {
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl PreProcessBasicBlock for AnalyzerPrePass {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        AnalyzerPrePass::pre_process_basic_block(this, block)
    }
}

pub trait PostProcessBasicBlock: Sized {
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl PostProcessBasicBlock for AnalyzerPrePass {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        AnalyzerPrePass::post_process_basic_block(this, block)
    }
}

pub trait Process_3: Sized {
    unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult;
}

impl Process_3 for AnalyzerPrePass {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        AnalyzerPrePass::process_phi(this, node, state)
    }
}

impl<NodeT: Copy> turbolev_graph_builder::Process_3<NodeT, ()> for AnalyzerPrePass {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, p2: *const ProcessingState) -> ProcessResult {
        AnalyzerPrePass::process_node::<NodeT>(this, node, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CandidateAnalyzer {
    pub data: *mut EscapeAnalysisData,
    pub tracer: Tracer,
}

impl CandidateAnalyzer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tracer::destroy(&raw mut (*this).tracer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) {
        (*this).data = data;
        Tracer::construct(&raw mut (*this).tracer, (*data).compilation_info);
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut InlinedAllocation, p2: *const ProcessingState) -> ProcessResult {
        if InlinedAllocation::has_been_analysed(node) && InlinedAllocation::has_escaped(node) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<41>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"Not recording already-escaping candidate\0"),
                    );
                }
            }
            return ProcessResult::Continue;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<31>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Recording potential candidate \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base.base, false, false),
                );
            }
        }
        // The GraphBuilder never creates ConsStrings for Turbolev since Turboshaft
        // has a StringEscapeAnalysis phase that takes care of elided non-escaping
        // NewConsString and StringConcat.
        // TODO(dmercadier): handle ConsStrings here as well; now that there is this
        // analysis there is no point in keeping StringEscapeAnalysis in Turboshaft.
        // If we're revisiting a loop, then {node} could already have an entry in
        // {candidates}, in which case its status shouldn't be kCannoElide
        // (otherwise the initial `if` in this function should have early-returned).
        // Recording as a new candidate for eliding. Note that, as mentioned above,
        // their might already be an entry for {node} in {candidates}, but we can
        // just safely override it.
        RawHashSetInlinedAllocationCandidateStatus::insert_move(
            &raw mut (*Self::candidates(this)).base.base.base,
            &mut pair::<*mut InlinedAllocation, CandidateStatus>::with_u1(node, CandidateStatus::CanMaybeElide),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<71>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"Process AssertEscapeAnalysisElided in CandidateAnalyzer: doing nothing\0"),
                );
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(this: *mut Self, node: *mut StoreMap, p2: *const ProcessingState) -> ProcessResult {
        let alloc_ = EscapeAnalysisData::try_get_candidate_inlined_allocation(
            (*this).data,
            StoreMap::value_input(node).node(),
            -1,
        );
        if !alloc_.is_null() {
            {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<2>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<15>(
                                    TraceLogger::shl::<i32>(
                                        TraceLogger::shl_i8::<33>(
                                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                            rt::literal(b"Process(StoreMap) for candidate \0"),
                                        ),
                                        MaglevGraphLabeller::node_id(
                                            Self::labeller(this),
                                            &raw const (*alloc_).base.base.base.base.base.base,
                                        ),
                                    ),
                                    rt::literal(b" (StoreMap id=\0"),
                                ),
                                MaglevGraphLabeller::node_id(
                                    Self::labeller(this),
                                    &raw const (*node).base.base.base.base.base,
                                ),
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
            }
            let map_node = Graph::get_constant((*(*this).data).graph, StoreMap::map(node).base.base);
            Self::process_field_store(
                this,
                &raw mut (*node).base.base.base.base.base,
                &raw mut (*alloc_).base.base.base.base,
                offset_of!(HeapObject, map) as i32,
                map_node,
            );
            return ProcessResult::Continue;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_field_store(
        this: *mut Self,
        node: *mut NodeBase,
        base: *mut ValueNode,
        offset: i32,
        mut value: *mut ValueNode,
    ) {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl::<i32>(
                    TraceLogger::shl_i8::<8>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<9>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<25>(
                                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                        rt::literal(b"ProcessFieldStore: base=\0"),
                                    ),
                                    MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*base).base.base),
                                ),
                                rt::literal(b" offset=\0"),
                            ),
                            offset,
                        ),
                        rt::literal(b" value=\0"),
                    ),
                    MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*value).base.base),
                );
            }
        }
        value = EscapeAnalysisData::resolve_base_value_node((*this).data, value, -1);
        let alloc_ = EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, base, -1);
        if !alloc_.is_null() {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<14>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<31>(
                                TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                rt::literal(b" > base is actually candidate:\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*base).base.base),
                        ),
                        rt::literal(b" => recording\0"),
                    );
                }
            }
            let key = EscapeAnalysisData::get_or_create_key((*this).data, alloc_, offset);
            let value_alloc = EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, value, -1);
            if !value_alloc.is_null() {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<25>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<23>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b" > Value is candidate:\0"),
                                ),
                                MaglevGraphLabeller::node_id(
                                    Self::labeller(this),
                                    &raw const (*value_alloc).base.base.base.base.base.base,
                                ),
                            ),
                            rt::literal(b" => recording dependency\0"),
                        );
                    }
                }
                EscapeAnalysisData::record_dependent_allocation((*this).data, alloc_, value_alloc);
            }
            SnapshotTableObjectField::set_key(Self::field_values(this), key, value);
        } else {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<76>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b" > base is not candidate; checking if value needs to be marked as escaping.\0"),
                    );
                }
            }
            EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, value, -1);
        }
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base, false, false),
                );
            }
        }
        Self::process_field_store(
            this,
            &raw mut (*node).base.base.base.base.base,
            StoreTaggedFieldNoWriteBarrier::object_input(node).node(),
            StoreTaggedFieldNoWriteBarrier::offset(node),
            StoreTaggedFieldNoWriteBarrier::value_input(node).node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base, false, false),
                );
            }
        }
        Self::process_field_store(
            this,
            &raw mut (*node).base.base.base.base.base,
            StoreTaggedFieldWithWriteBarrier::object_input(node).node(),
            StoreTaggedFieldWithWriteBarrier::offset(node),
            StoreTaggedFieldWithWriteBarrier::value_input(node).node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(
        this: *mut Self,
        node: *mut StoreInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base, false, false),
                );
            }
        }
        Self::process_field_store(
            this,
            &raw mut (*node).base.base.base.base.base,
            StoreInt32::object_input(node).node(),
            StoreInt32::offset(node),
            StoreInt32::value_input(node).node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fixed_array_store<StoreT: Copy>(this: *mut Self, node: *mut StoreT) -> ProcessResult
    where
        StoreT: IndexInput + ElementsInput + ValueInput,
    {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        let index_node = NodeBase::try_cast::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(
            &raw mut (*<StoreT as IndexInput>::index_input(node).node()).base.base,
        );
        if !index_node.is_null() {
            let index = Int32Constant::value(index_node);
            // Note that in unreachable code, {index} could be negative or too large,
            // but this shouldn't be possible here, since the GraphOptimizer should
            // truncate the graph in such cases.
            check!(
                index >= 0 && index as u32 <= FixedArray::MAX_LENGTH,
                c"index >= 0 && static_cast<uint32_t>(index) <= FixedArrayT::kMaxLength"
            );
            let offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index);
            Self::process_field_store(
                this,
                node as *mut NodeBase,
                <StoreT as ElementsInput>::elements_input(node).node(),
                offset,
                <StoreT as ValueInput>::value_input(node).node(),
            );
            return ProcessResult::Continue;
        }
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array.
        EscapeAnalysisData::mark_as_escaped_if_candidate(
            (*this).data,
            <StoreT as ElementsInput>::elements_input(node).node(),
            -1,
        );
        EscapeAnalysisData::mark_as_escaped_if_candidate(
            (*this).data,
            <StoreT as ValueInput>::value_input(node).node(),
            -1,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps<CheckMapsT: Copy>(this: *mut Self, node: *mut CheckMapsT) -> ProcessResult
    where
        CheckMapsT: ReceiverInput + Maps,
    {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        let alloc_ = EscapeAnalysisData::try_get_candidate_inlined_allocation(
            (*this).data,
            <CheckMapsT as ReceiverInput>::receiver_input(node).node(),
            -1,
        );
        if !alloc_.is_null() {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl::<i32>(
                        TraceLogger::shl_i8::<26>(
                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                            rt::literal(b" > receiver is candidate:\0"),
                        ),
                        MaglevGraphLabeller::node_id(
                            Self::labeller(this),
                            &raw const (*alloc_).base.base.base.base.base.base,
                        ),
                    );
                }
            }
            if !Self::is_guaranteed_to_pass_map_check(this, alloc_, <CheckMapsT as Maps>::maps(node)) {
                // TODO(dmercadier): we could also make sure that at least one of
                // {possible_maps} is in {allowed_map}; otherwise we can just deopt (but
                // it might still be worth to elide the object, since this might be a
                // path that's never reached at runtime!). Well not quite: this is also
                // called from CheckMapsWithMigration, which shouldn't deopt when the
                // map is wrong but instead try to migrate it...
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<66>(
                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                            rt::literal(b" >> object doesn't have the correct map. Removing from candidates\0"),
                        );
                    }
                }
                EscapeAnalysisData::mark_as_escaped((*this).data, alloc_);
            } else if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<55>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b" >> object is guranteed to pass Map check; will remove\0"),
                    );
                }
            }
            return ProcessResult::Continue;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(dmercadier): consider running proper DCE before escape analysis
        // to not block escape analysis on dead nodes.

        let mut range = NodeBase::inputs(node as *mut NodeBase);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            let input_node = EscapeAnalysisData::resolve_base((*this).data, input, -1);
            EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, input_node, -1);
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(dmercadier): consider running proper DCE before escape analysis
        // to not block escape analysis on dead nodes.

        let mut range = NodeBase::inputs(node as *mut NodeBase);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            let input_node = EscapeAnalysisData::resolve_base((*this).data, input, -1);
            EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, input_node, -1);
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        // Because lazy frame states can generate stack trace, we must prevent
        // eliding their "receiver" and "function" fields.
        Self::mark_frame_state_receiver_and_function_as_escaping(
            this,
            DeoptInfo::top_frame(NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fixed_array_store_fixed_double_array(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        let index_node = NodeBase::try_cast::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(
            &raw mut (*StoreFixedDoubleArrayElementT::<
                StoreFixedDoubleArrayElement,
                { ValueRepresentation::Float64 as u8 },
            >::index_input(
                node as *mut StoreFixedDoubleArrayElementT<
                    StoreFixedDoubleArrayElement,
                    { ValueRepresentation::Float64 as u8 },
                >,
            )
            .node())
            .base
            .base,
        );
        if !index_node.is_null() {
            let index = Int32Constant::value(index_node);
            // Note that in unreachable code, {index} could be negative or too large,
            // but this shouldn't be possible here, since the GraphOptimizer should
            // truncate the graph in such cases.
            check!(
                index >= 0 && index as u32 <= MAX_LENGTH,
                c"index >= 0 && static_cast<uint32_t>(index) <= FixedArrayT::kMaxLength"
            );
            let offset = <PrimitiveArrayBase<FixedDoubleArray, f64>>::offset_of_element_at_fixed_double_array(index);
            Self::process_field_store(this, node as *mut NodeBase, StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::elements_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node(), offset, StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::value_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node());
            return ProcessResult::Continue;
        }
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array.
        EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::elements_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node(), -1);
        EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::value_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node(), -1);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_fixed_array_store::<StoreFixedArrayElementNoWriteBarrier>(this, node)
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_fixed_array_store::<StoreFixedArrayElementWithWriteBarrier>(this, node)
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_fixed_array_store_fixed_double_array(this, node)
    }

    #[inline]
    pub unsafe fn process_store_float64(
        this: *mut Self,
        node: *mut StoreFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base, false, false),
                );
            }
        }
        Self::process_field_store(
            this,
            &raw mut (*node).base.base.base.base.base,
            StoreFloat64::object_input(node).node(),
            StoreFloat64::offset(node),
            StoreFloat64::value_input(node).node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn is_guaranteed_to_pass_map_check(
        this: *mut Self,
        alloc_: *mut InlinedAllocation,
        maps: *const ZoneCompactSet<MapRef>,
    ) -> bool {
        // We need to make sure that all of the maps that this object could have
        // at this point would pass this CheckMaps. If it isn't the case, then we
        // just bail out on eliding this candidate.
        // TODO(dmercadier): it's possible that control-flow is set up in a way
        // that this CheckMaps will indeed pass but we don't realize it. For
        // instance:
        //
        //    let o = { x : 42 }; // MapA
        //    if (b) { o.y = 17; } // transition to MapB
        //    if (b) { return o.y; }
        //
        // Here, `return o.y` will lead to inserting a CheckMaps, but at this point
        // the set of possible maps with contain both MapA and MapB (assuming no
        // double-diamond elimination of course), and so we'll wrongly mark this
        // candidate as escaping. Instead of marking {alloc} as escaped, we could
        // just keep going, and in the Elider, replace this CheckMaps by a similar
        // node that doesn't load the map but take it as input.
        rt::object!(SmallVector<MapRef, 8>, possible_maps = EscapeAnalysisData::get_maps((*this).data, alloc_));
        for object_map in
            rt::values(<SmallVector<MapRef, 8>>::begin(possible_maps), <SmallVector<MapRef, 8>>::end(possible_maps))
        {
            let mut map_found = false;
            let mut begin = ZoneCompactSet::<MapRef>::begin(maps);
            let end = ZoneCompactSet::<MapRef>::end(maps);
            while begin.ne(end) {
                let allowed_map = begin.deref();
                if eq_object_ref(object_map.base.base, allowed_map.base.base) {
                    map_found = true;
                    break;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            if !map_found {
                // //TODO(dmercadier): Here we could just proceed and then insert a
                // CheckMapsWithAlreadyLoadedMap with the dynamic Map as input. Except
                // that CheckMapsWithAlreadyLoadedMap takes the Object as input, but I
                // don't think that it needs to.
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn process_check_maps_(
        this: *mut Self,
        node: *mut CheckMaps,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMaps>(this, node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMapsWithMigration>(this, node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMapsWithMigrationAndDeopt>(this, node)
    }

    #[inline]
    pub unsafe fn process_assume_map(this: *mut Self, p1: *mut AssumeMap, p2: *const ProcessingState) -> ProcessResult {
        // Shouldn't make its input escape.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        this: *mut Self,
        mut node: *mut LoadTaggedField,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // Shouldn't make its input escape.
        let mut resolved = EscapeAnalysisData::resolve_load_base(
            (*this).data,
            LoadTaggedField::value_input(node),
            LoadTaggedField::offset(node),
            node as *mut ValueNode,
            -1,
        );
        RawHashMapLoadTaggedField::insert_or_assign::<*mut LoadTaggedField>(
            &raw mut (*(*this).data).loaded_values.base.base,
            &raw mut node,
            &raw mut resolved,
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array. For now, we just go to the generic Process
        // overload.
        Self::process_node_node_base(this, &raw mut (*node).base.base.base.base.base.base, state)
    }

    #[inline]
    pub unsafe fn process_load_float64(
        this: *mut Self,
        node: *mut LoadFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*node).base.base),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base, false, false),
                );
            }
        }
        // Not escaping input.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // Only need to escape the input if the input is non-constant.
        if !NodeBase::is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(
            &raw const (*LoadFixedDoubleArrayElement::index_input(node).node()).base.base,
        ) {
            // TODO(dmercadier): handle non-constant indices. This will require
            // stack-allocating the array.
            EscapeAnalysisData::mark_as_escaped_if_candidate(
                (*this).data,
                LoadFixedDoubleArrayElement::elements_input(node).node(),
                -1,
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // No need to invalidate: if either {left_input} or {right_input} can be
        // elided but not the other one, then they are not the same object. And if
        // they both can be elided, then we can check if they are the same object or
        // not.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, phi: *mut Phi) {
        // TODO(dmercadier): enable merging escape analysis candidates when they
        // flow into Phis.
        // When visiting a loop header for the 1st time, the backedge predecessor
        // has no snapshot yet, and thus no value to look up: its inputs are handled
        // by mark_escaping_loop_phi_backedges when reaching the JumpLoop instead.
        let mut i: i32 = 0;
        while i < (*(*this).data).merged_predecessor_count {
            let input = NodeBase::input_node(&raw mut (*phi).base.base, i);
            // Note the `, i` in the call to mark_as_escaped_if_candidate: this is the
            // reason for this overload: not all Phi inputs dominate the current block
            // (they only have to dominate the corresponding predecessor), and so this
            // `i` will be used when querying the FieldValuesTable to look up values
            // in `i`th predecessor instead of in the current block.
            EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, input, i);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn process_phi_(this: *mut Self, phi: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        Self::process_phi(this, phi);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        // TODO(dmercadier): consider running proper DCE before escape analysis
        // to not block escape analysis on dead nodes.

        let mut range = NodeBase::inputs(node);
        let mut begin = transform_view::<NodeBaseInputsClosure>::begin(&raw mut range);
        let end = transform_view::<NodeBaseInputsClosure>::end(&raw mut range);
        while !eq_iterator::<NodeBaseInputsClosure>(begin, end) {
            let input = begin.deref::<Input, 0>();
            let input_node = EscapeAnalysisData::resolve_base((*this).data, input, -1);
            EscapeAnalysisData::mark_as_escaped_if_candidate((*this).data, input_node, -1);
            transform_view_iterator::<NodeBaseInputsClosure>::inc(&raw mut begin);
        }
        ProcessResult::Continue
    }

    /// TODO(dmercadier): could this use DeoptInfoVisitor::visit_single_frame?
    #[inline]
    pub unsafe fn mark_frame_state_receiver_and_function_as_escaping(this: *mut Self, frame: *const DeoptFrame) {
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::mark_frame_state_receiver_and_function_as_escaping(this, DeoptFrame::parent_const(frame));
        }
        match DeoptFrame::type_(frame) {
            FrameType::InterpretedFrame => {
                let interpreted_frame = DeoptFrame::as_interpreted(frame);
                EscapeAnalysisData::mark_as_escaped_if_candidate(
                    (*this).data,
                    InterpretedDeoptFrame::closure_const(interpreted_frame),
                    -1,
                );
                CompactInterpreterFrameState::for_each_value_const::<MarkFrameStateReceiverAndFunctionAsEscapingClosure>(
                    InterpretedDeoptFrame::frame_state(interpreted_frame),
                    InterpretedDeoptFrame::unit(interpreted_frame),
                    &mut MarkFrameStateReceiverAndFunctionAsEscapingClosure { this_: this },
                );
            }
            FrameType::BuiltinContinuationFrame => {
                let continuation_frame = DeoptFrame::as_builtin_continuation(frame);
                if !BuiltinContinuationDeoptFrame::parameters(continuation_frame).empty() {
                    EscapeAnalysisData::mark_as_escaped_if_candidate(
                        (*this).data,
                        *BuiltinContinuationDeoptFrame::parameters(continuation_frame).front(),
                        -1,
                    );
                }
            }
            FrameType::InlinedArgumentsFrame | FrameType::ConstructInvokeStubFrame => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkFrameStateReceiverAndFunctionAsEscapingClosure {
    pub this_: *mut CandidateAnalyzer,
}

impl MarkFrameStateReceiverAndFunctionAsEscapingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        // TODO(dmercadier): maglev checks function_closure here, but I
        // don't think that's possible right? Or, if it is, it should be a
        // duplicate with interprete_frame.closure, no?
        if reg.eq(Register::receiver()) || reg.eq(Register::function_closure()) {
            EscapeAnalysisData::mark_as_escaped_if_candidate((*(*this).this_).data, node, -1);
        }
    }
}

impl CandidateAnalyzer {
    #[inline]
    pub unsafe fn field_values(this: *mut Self) -> *mut SnapshotTableObjectField {
        &raw mut (*(*this).data).field_values
    }

    #[inline]
    pub unsafe fn labeller(this: *mut Self) -> *mut MaglevGraphLabeller { EscapeAnalysisData::labeller((*this).data) }

    #[inline]
    pub unsafe fn candidates(this: *mut Self) -> *mut ZoneAbslFlatHashMapCandidateStatus {
        &raw mut (*(*this).data).candidates
    }
}

pub trait Process<T>: Sized {
    unsafe fn process(this: *mut CandidateAnalyzer, node: *mut T, p2: *const ProcessingState) -> ProcessResult;
}

impl Process<StoreMap> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreMap, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_store_map(this, node, p2)
    }
}

impl Process<StoreTaggedFieldNoWriteBarrier> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_store_tagged_field_no_write_barrier(this, node, p2)
    }
}

impl Process<StoreTaggedFieldWithWriteBarrier> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_store_tagged_field_with_write_barrier(this, node, p2)
    }
}

impl Process<StoreInt32> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreInt32, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_store_int32(this, node, p2)
    }
}

impl Process<StoreFixedArrayElementNoWriteBarrier> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_store_fixed_array_element_no_write_barrier(this, node, p2)
    }
}

impl Process<StoreFixedArrayElementWithWriteBarrier> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_store_fixed_array_element_with_write_barrier(this, node, p2)
    }
}

impl Process<StoreFixedDoubleArrayElement> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_store_fixed_double_array_element(this, node, p2)
    }
}

impl Process<StoreFloat64> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreFloat64, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_store_float64(this, node, p2)
    }
}

impl Process<CheckMaps> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMaps, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_check_maps_(this, node, p2)
    }
}

impl Process<CheckMapsWithMigration> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMapsWithMigration, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_check_maps_with_migration(this, node, p2)
    }
}

impl Process<CheckMapsWithMigrationAndDeopt> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_check_maps_with_migration_and_deopt(this, node, p2)
    }
}

impl Process<AssumeMap> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, p1: *mut AssumeMap, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_assume_map(this, p1, p2)
    }
}

impl Process<LoadTaggedField> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadTaggedField, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_load_tagged_field(this, node, p2)
    }
}

impl Process<LoadFixedArrayElement> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_load_fixed_array_element(this, node, state)
    }
}

impl Process<LoadFloat64> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadFloat64, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_load_float64(this, node, p2)
    }
}

impl Process<LoadFixedDoubleArrayElement> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_load_fixed_double_array_element(this, node, p2)
    }
}

impl Process<BranchIfReferenceEqual> for CandidateAnalyzer {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BranchIfReferenceEqual, p2: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_branch_if_reference_equal(this, node, p2)
    }
}

impl Call<ValueNode> for MarkFrameStateReceiverAndFunctionAsEscapingClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut ValueNode, reg: Register) {
        MarkFrameStateReceiverAndFunctionAsEscapingClosure::call(this, node, reg)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTracker {
    pub base: CandidateAnalyzer,
    pub data: *mut EscapeAnalysisData,
    pub block_snapshots: ZoneAbslFlatHashMapMaybeSnapshot,
    /// Stores the Phi nodes created at the loop header during the previous
    /// iteration of the loop analysis.
    ///
    /// When merging the loop entry and backedge values on a revisit, we look up
    /// the keys in this vector to reuse the existing Phis (updating their backedge
    /// inputs in-place if they changed) rather than allocating new ones.
    /// This is required to:
    ///   1) Prevent duplicating Phi nodes in the Zone on every revisit.
    ///   2) Ensure the loop analysis converges (otherwise, creating new Phis on
    ///   every merge would trigger infinite loop revisits).
    ///
    /// This must be cleared before analyzing non-loop merges to prevent loop Phis
    /// from being incorrectly reused inside the loop body.
    pub old_phis: ZoneVectorPhi,
    pub tracer: Tracer,
}

impl FieldValuesTracker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Tracer::destroy(&raw mut (*this).tracer);
        ZoneAbslFlatHashMapMaybeSnapshot::destroy(&raw mut (*this).block_snapshots);
        CandidateAnalyzer::destroy(this as *mut CandidateAnalyzer);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for FieldValuesTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FieldValuesTracker::destroy(this) }
}

impl FieldValuesTracker {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) {
        CandidateAnalyzer::construct(this as *mut CandidateAnalyzer, data);
        (*this).data = data;
        ZoneAbslFlatHashMapMaybeSnapshot::construct(&raw mut (*this).block_snapshots, (*data).zone, 0);
        (*this).old_phis = ZoneVectorPhi::new((*data).zone);
        Tracer::construct(&raw mut (*this).tracer, (*data).compilation_info);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl::<u32>(
                    TraceLogger::shl_i8::<22>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"PreProcessBasicBlock \0"),
                    ),
                    BasicBlock::id(block),
                );
            }
        }
        if BasicBlock::is_loop(block) {
            ZoneVector::<EscapeAnalysisDataLoopHeader>::push_back_move(
                &raw mut (*(*this).data).loop_stack,
                &mut EscapeAnalysisDataLoopHeader { header: block, has_escaped_candidate: false },
            );
        }
        ZoneVectorPhi::clear(&raw mut (*this).old_phis);
        let new_phis_it = RawHashSetBasicBlockPtrPairZoneAllocatorPhi::find::<
            *mut BasicBlock,
            map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
            FlatHashMapPolicyBase,
        >(&raw mut (*Self::new_phis(this)).base.base.base, &raw const block);
        if ne_4::<
            FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>,
            HashEqHash<*mut BasicBlock>,
            HashEqEq<*mut BasicBlock>,
            pair<*mut BasicBlock, *mut ZoneVectorPhi>,
            map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
        >(
            &raw const new_phis_it,
            &RawHashSetBasicBlockPtrPairZoneAllocatorPhi::end::<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>>(
                &raw mut (*Self::new_phis(this)).base.base.base,
            ),
        ) {
            // We are revisiting this block because of a loop.
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<29>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> clearing previous new Phis\0"),
                    );
                }
            }
            if BasicBlock::is_loop(block) {
                ZoneVectorPhi::swap(
                    &raw mut (*this).old_phis,
                    (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi::arrow(&raw const new_phis_it)).second,
                );
            } else {
                ZoneVectorPhi::clear(
                    (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi::arrow(&raw const new_phis_it)).second,
                );
            }
        }
        // The PrePass should make escape analysis bail on exception handlers.
        Self::create_snapshot_for(this, block);
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn create_snapshot_for(this: *mut Self, mut block: *mut BasicBlock) -> bool {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl::<u32>(
                    TraceLogger::shl_i8::<21>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> CreateSnapshotFor \0"),
                    ),
                    BasicBlock::id(block),
                );
            }
        }
        rt::object!(predecessors_snapshots = SmallVectorSnapshotTableSnapshot4::construct_5());
        BasicBlock::for_each_predecessor::<FieldValuesTrackerCreateSnapshotForClosure_2>(
            block,
            &mut FieldValuesTrackerCreateSnapshotForClosure_2 { this_: this, predecessors_snapshots },
        );
        let mut predecessor_count = SmallVectorSnapshotTableSnapshot4::size(predecessors_snapshots) as i32;
        (*(*this).data).merged_predecessor_count = predecessor_count;
        let mut state = optional::<*mut MergePointInterpreterFrameState>::new_4();
        if BasicBlock::has_state(block) {
            state = optional::<*mut MergePointInterpreterFrameState>::from_v(BasicBlock::state(block));
        }
        let mut need_revisit = false;
        let merge_field_values = FieldValuesTrackerCreateSnapshotForClosure {
            this_: this,
            block: &raw mut block,
            need_revisit: &raw mut need_revisit,
            predecessor_count: &raw mut predecessor_count,
            state: &raw mut state,
        };
        SnapshotTableObjectField::start_new_snapshot_with_change_callback::<
            FieldValuesTrackerCreateSnapshotForClosure,
            NoChangeCallback,
            (),
        >(
            Self::field_values(this),
            vector_of::<SmallVectorSnapshotTableSnapshot4, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>(
                predecessors_snapshots,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_field_values,
            &NoChangeCallback { _empty: 0 },
        );
        need_revisit
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTrackerCreateSnapshotForClosure_2 {
    pub this_: *mut FieldValuesTracker,
    pub predecessors_snapshots: *mut SmallVectorSnapshotTableSnapshot4,
}

impl FieldValuesTrackerCreateSnapshotForClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut pred: *mut BasicBlock) {
        let pred_snapshot = *RawHashMapBasicBlockMaybeSnapshot::index_ptr_ref(
            &raw mut (*(*this).this_).block_snapshots.base.base,
            &raw mut pred,
        );
        if pred_snapshot.has_value() {
            SmallVectorSnapshotTableSnapshot4::push_back((*this).predecessors_snapshots, pred_snapshot.value());
        } else {
            // If we are visiting a loop header for the 1st time, then the backedge
            // predecessor won't have a value yet.
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTrackerCreateSnapshotForClosure {
    pub this_: *mut FieldValuesTracker,
    pub block: *mut *mut BasicBlock,
    pub need_revisit: *mut bool,
    pub predecessor_count: *mut i32,
    pub state: *mut optional<*mut MergePointInterpreterFrameState>,
}

impl FieldValuesTrackerCreateSnapshotForClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut key: SnapshotTableKeyObjectField,
        predecessors: ConstVector<*mut ValueNode>,
    ) -> *mut ValueNode {
        if EscapeAnalysisData::has_escaped(
            (*(*this).this_).data,
            (*SnapshotTableKeyObjectField::data(&raw mut key)).base,
        ) {
            // No need to bother introducing phis since this allocation has escaped.
            return std::ptr::null_mut::<ValueNode>();
        }
        let mut all_predecessors_equal = true;
        for pred in rt::values(predecessors.begin(), predecessors.end()) {
            if pred.is_null() {
                if BasicBlock::is_loop(*(*this).block) && !(*predecessors.index(0)).is_null() {
                    // The allocation had a value for this field when entering the loop,
                    // but doesn't have one on the backedge (which can happen when a
                    // generator resume jumps into the middle of the loop, bypassing
                    // the allocation).
                    EscapeAnalysisData::mark_as_escaped(
                        (*(*this).this_).data,
                        (*SnapshotTableKeyObjectField::data(&raw mut key)).base,
                    );
                    *(*this).need_revisit = true;
                }
                // This means that the allocation is not available on all predecessor
                // paths. This is not an issue: either it will flow into a phi, in
                // which case it will be invalidated, or it doesn't, in which case
                // it's not "available" anymore and thus doesn't escape some subgraph
                // (like a loop body for instance).
                return std::ptr::null_mut::<ValueNode>();
            }
            if pred != *predecessors.index(0) {
                all_predecessors_equal = false;
            }
        }
        if all_predecessors_equal {
            // All of the predecessors have the same value recorded for {key}, so
            // there is no need to insert a Phi.
            for at_2 in rt::each(
                ZoneVectorPhi::begin(&raw mut (*(*this).this_).old_phis),
                ZoneVectorPhi::end(&raw mut (*(*this).this_).old_phis),
            ) {
                let pair { first: phi, second: other_key } = *at_2;
                if other_key.eq(key) {
                    // If there was already a Phi in {old_phis} for {key}, then it
                    // might be referenced within the loop. We thus overwrite it with an
                    // Identity so that those references remain valid. Note that there
                    // is no need to trigger a loop revisit in such a case, since loop
                    // phis are anyways treated as opaque (which means that replacing a
                    // Phi with a non-phi doesn't invalidate any previous decisions).
                    // Also note that {phi} will not be added to the graph, but that's
                    // fine: the MaglevGraphOptimizer that runs after this phase will
                    // take care of rewiring the users to bypass this Identity.
                    NodeBase::overwrite_with_identity_to(&raw mut (*phi).base.base, *predecessors.index(0));
                    break;
                }
            }
            return *predecessors.index(0);
        }
        // Check representation mismatch
        let first_pred_repr = ValueNode::value_representation(*predecessors.index(0));
        let mut representation_mismatch = false;
        for i in 1..*(*this).predecessor_count {
            if first_pred_repr != ValueNode::value_representation(*predecessors.index(i as usize)) {
                representation_mismatch = true;
                break;
            }
        }
        if representation_mismatch {
            // This can happen due to type confusion on dead branches where we
            // perform type-unsafe stores (e.g. storing a Float64 to a field that
            // is tracked as Tagged on another path).
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*(*this).this_).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*(*this).this_).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*(*this).this_).tracer);
                    TraceLogger::shl_i8::<18>(
                        TraceLogger::shl_4::<*const PrintNode>(
                            TraceLogger::shl_i8::<3>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<2>(
                                        TraceLogger::shl_i8::<5>(
                                            TraceLogger::shl::<i32>(
                                                TraceLogger::shl_i8::<33>(
                                                    TraceLogger::shl_i8::<19>(
                                                        t.live(),
                                                        rt::literal(b"[escape-analysis] \0"),
                                                    ),
                                                    rt::literal(b"Representation mismatch for key \0"),
                                                ),
                                                (*SnapshotTableKeyObjectField::data(&raw mut key)).offset,
                                            ),
                                            rt::literal(b" of \0"),
                                        ),
                                        rt::literal(b"n\0"),
                                    ),
                                    MaglevGraphLabeller::node_id(
                                        FieldValuesTracker::labeller((*this).this_),
                                        &raw const (*(*SnapshotTableKeyObjectField::data(&raw mut key)).base)
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                    ),
                                ),
                                rt::literal(b": \0"),
                            ),
                            &PrintNode::new(
                                &raw const (*(*SnapshotTableKeyObjectField::data(&raw mut key)).base)
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                false,
                                false,
                            ),
                        ),
                        rt::literal(b" -> escaping base\0"),
                    );
                }
            }
            EscapeAnalysisData::mark_as_escaped(
                (*(*this).this_).data,
                (*SnapshotTableKeyObjectField::data(&raw mut key)).base,
            );
            *(*this).need_revisit = true;
            return std::ptr::null_mut::<ValueNode>();
        }
        // Trying to find an already-created Phi for this field. If we find it, we
        // reuse it, for 2 reasons:
        //
        //   - performance (always): we avoid reallocating a new phi.
        //
        //   - correctness / termination (when {is_loop_fixpoint_check} is true):
        //     if there is already a Phi for this field, we reuse it and do not
        //     trigger a revisit of the loop. Creating a brand new phi would
        //     trigger loop revisits forever (since it always sets {need_revisit}
        //     to true).
        //
        // Note that when {is_loop_fixpoint_check} is false (for example, when an
        // outer loop revisits an inner loop), the forward-edge predecessor of
        // the inner loop header may have changed across outer-loop iterations.
        // Therefore, we update any changed inputs on the reused Phi to match the
        // incoming predecessors.
        for at_3 in rt::each(
            ZoneVectorPhi::begin(&raw mut (*(*this).this_).old_phis),
            ZoneVectorPhi::end(&raw mut (*(*this).this_).old_phis),
        ) {
            let pair { first: phi, second: other_key } = *at_3;
            if !other_key.eq(key) {
                continue;
            }
            let mut any_input_changed = false;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*phi).base.base) {
                if NodeBase::input_node(&raw mut (*phi).base.base, i) != *predecessors.index(i as usize) {
                    NodeBase::change_input(&raw mut (*phi).base.base, i, *predecessors.index(i as usize));
                    any_input_changed = true;
                }
                i += 1;
            }
            FieldValuesTracker::register_new_phi((*this).this_, phi, *(*this).block, key);
            if any_input_changed {
                CandidateAnalyzer::process_phi((*this).this_ as *mut CandidateAnalyzer, phi);
            }
            return phi as *mut ValueNode;
        }
        // The "owner" field of Phis is just used for exception phis late in the
        // Maglev backend (register allocator / code generator), which new Phis
        // inserted here will never be used for (since this phase is only used for
        // Turbolev). As such, we can use anything for the owner, and thus use
        // `Register::invalid_value`.
        let fake_owner = Register { index: i32::MAX };
        // A loop header has a single forward edge, so its first visit merges a
        // single predecessor and returns above without reaching this point. By
        // the time a loop phi is created here, the backedge has been visited too.
        // TODO(dmercadier): instead of creating a proper Phi (which are 64 bytes
        // long + inputs!), we could have a custom "PseudoPhi" (name tbd)
        // structure that contains the bare minimum and would basically just be a
        // vector of Union(ValueNodes, PseudoPhi)., and only create real Phis in
        // the elider once we're sure that we're going to need them.
        let phi = NodeBase::make_usize_usize_2::<
            *mut *mut MergePointInterpreterFrameState,
            *const Register,
            Phi,
            *mut *mut MergePointInterpreterFrameState,
            *const Register,
            0,
        >(
            FieldValuesTracker::zone((*this).this_),
            *(*this).predecessor_count as usize,
            optional::<*mut MergePointInterpreterFrameState>::value_mut((*this).state),
            &raw const fake_owner,
        );
        // TODO(dmercadier): should we register Phis only once we're sure that
        // we'll add them to the graph? (which happens in
        // EliderBase::PostProcessBasicBlock)
        MaglevGraphLabeller::register_node(FieldValuesTracker::labeller((*this).this_), &raw const (*phi).base.base);
        let mut i: i32 = 0;
        while i < *(*this).predecessor_count {
            NodeBase::set_input(&raw mut (*phi).base.base, i, *predecessors.index(i as usize));
            i += 1;
        }
        NodeBase::change_representation(
            &raw mut (*phi).base.base,
            ValueNode::value_representation(*predecessors.index(0)),
        );
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*(*this).this_).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*(*this).this_).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*(*this).this_).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<21>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b">> Created new phi: \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                FieldValuesTracker::labeller((*this).this_),
                                &raw const (*phi).base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*phi).base.base, false, false),
                );
            }
        }
        *(*this).need_revisit = true;
        FieldValuesTracker::register_new_phi((*this).this_, phi, *(*this).block, key);
        // We need to call `process_phi` because an input of this phi could be an
        // eliding candidate, in which case we need to invalidate it.
        CandidateAnalyzer::process_phi((*this).this_ as *mut CandidateAnalyzer, phi);
        phi as *mut ValueNode
    }
}

impl FieldValuesTracker {
    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, mut block: *mut BasicBlock) -> BlockProcessResult {
        let snapshot = SnapshotTableObjectField::seal_2(Self::field_values(this));
        *RawHashMapBasicBlockMaybeSnapshot::index_ptr_ref(&raw mut (*this).block_snapshots.base.base, &raw mut block) =
            MaybeSnapshot::<*mut ValueNode, ObjectField>::with_snapshot(snapshot);
        let jump_loop = NodeBase::try_cast::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>(
            BasicBlock::control_node(block) as *mut NodeBase,
        );
        if !jump_loop.is_null() {
            let loop_header = UnconditionalControlNode::target(&raw const (*jump_loop).base.base.base.base);
            // Any candidate flowing into a backedge need to be invalidated. When this
            // happens, mark_as_escaped will be called, which might set
            // has_escaped_candidate for the current loop, which could trigger a
            // revisit of the current loop. This means that it's important to run
            // mark_escaping_loop_phi_backedges before popping the current loop from
            // `data.loop_stack`.
            Self::mark_escaping_loop_phi_backedges(this, loop_header);
            // Loop phis backedges need to be patched when we have just revisited the
            // loop: when creating the loop phis initially we were using the old
            // backedge value (since it's the only one that we had), and we're now
            // patching it with the correct value.
            //
            // Note that the fact that a loop phi needs to be patched isn't a reason
            // to revisit the loop: while visiting the loop, phis are treated as
            // opaque and we don't make any decisions that depend on the values of
            // the inputs of a Phi. So, changing the backedge input of loop phis
            // will not lead to making any different decision when revisiting the
            // loop.
            //
            // Similarly to mark_escaping_loop_phi_backedges above, patch_loop_phis_backedges
            // needs to be called before popping the current loop from
            // `data.loop_stack` to ensure that if `mark_as_escaped(alloc)` is called
            // inside it, it will find the current loop on the stack if needed.
            Self::patch_loop_phis_backedges(this, loop_header, snapshot);
            let has_escaped_candidate =
                (*ZoneVector::<EscapeAnalysisDataLoopHeader>::back(&raw mut (*(*this).data).loop_stack))
                    .has_escaped_candidate;
            ZoneVector::<EscapeAnalysisDataLoopHeader>::pop_back(&raw mut (*(*this).data).loop_stack);
            let prev_header_phis =
                RawHashSetBasicBlockPtrPairZoneAllocatorPhi::find::<
                    *mut BasicBlock,
                    map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
                    FlatHashMapPolicyBase,
                >(&raw mut (*Self::new_phis(this)).base.base.base, &raw const loop_header);
            if ne_4::<
                FlatHashMapPolicy<*mut BasicBlock, *mut ZoneVectorPhi>,
                HashEqHash<*mut BasicBlock>,
                HashEqEq<*mut BasicBlock>,
                pair<*mut BasicBlock, *mut ZoneVectorPhi>,
                map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
            >(
                &raw const prev_header_phis,
                &RawHashSetBasicBlockPtrPairZoneAllocatorPhi::end::<map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>>(
                    &raw mut (*Self::new_phis(this)).base.base.base,
                ),
            ) {
                ZoneVectorPhi::assign_move(
                    &raw mut (*this).old_phis,
                    (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi::arrow(&raw const prev_header_phis)).second,
                );
                ZoneVectorPhi::clear(
                    (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi::arrow(&raw const prev_header_phis)).second,
                );
            }
            // TODO(dmercadier): we could try to reuse the snapshot created by
            // create_snapshot_for when revisiting the loop, instead of discarding it
            // and recomputing it afterwards.
            let needs_revisit = has_escaped_candidate || Self::create_snapshot_for(this, loop_header);
            if needs_revisit {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<20>(
                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                            rt::literal(b"> Will revisit loop\0"),
                        );
                    }
                }
                // Discarding temporary snapshot.
                if !SnapshotTableObjectField::is_sealed(Self::field_values(this)) {
                    SnapshotTableObjectField::seal_2(Self::field_values(this));
                }
                // TODO(dmercadier): instead of revisiting loops one by one, we could
                // instead re-run the whole processor (similar to what the
                // `RangeProcessor` does).
                return BlockProcessResult::RevisitLoop;
            } else {
                // Discarding temporary snapshot.
                if !SnapshotTableObjectField::is_sealed(Self::field_values(this)) {
                    SnapshotTableObjectField::seal_2(Self::field_values(this));
                }
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn patch_loop_phis_backedges(
        this: *mut Self,
        header: *mut BasicBlock,
        backedge_snapshot: SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
    ) {
        if !RawHashSetBasicBlockPtrPairZoneAllocatorPhi::contains::<
            *mut BasicBlock,
            map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
            FlatHashMapPolicyBase,
        >(&raw const (*Self::new_phis(this)).base.base.base, &raw const header)
        {
            return;
        }
        // TODO(dmercadier): introduce a notion of "temporary read-only snapshot" in
        // the SnapshotTable, and start such a temporary read-only snapshot here.
        // This would be similar to the TemporaryVariableSnapshots that the
        // VariableReducer creates in Turboshaft.
        SnapshotTableObjectField::start_new_snapshot_initializer_list::<NoChangeCallback>(
            Self::field_values(this),
            InitializerListSnapshotTableSnapshot_6 {
                __begin: &[backedge_snapshot] as *const [SnapshotTableSnapshot<*mut ValueNode, ObjectField>; 1]
                    as *const SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                __size: 1,
            },
            &NoChangeCallback { _empty: 0 },
        );
        let range = *RawHashMapBasicBlockPhi::at::<*mut BasicBlock>(
            &raw mut (*Self::new_phis(this)).base.base,
            &raw const header,
        );
        for at_1 in rt::each(ZoneVectorPhi::begin(range), ZoneVectorPhi::end(range)) {
            let parts = at_1;
            let phi = &raw mut (*parts).first;
            let key = &raw mut (*parts).second;
            let alloc_ = (*SnapshotTableKeyObjectField::data(key)).base;
            if EscapeAnalysisData::has_escaped((*this).data, alloc_) {
                // If {alloc} was marked as escaping while visiting the loop, there is
                // no need to patch its backedge, in particular since calling
                // `fields_values().Get(key)` could produce a garbage value.
                continue;
            }
            let backedge_val = EscapeAnalysisData::get_field_value((*this).data, *key);
            let backedge_alloc =
                EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, backedge_val, -1);
            if !backedge_alloc.is_null() {
                // The backedge is an allocation that flows into a newly created loop
                // phi (which will be turned into a regular phi during the Elider
                // phase). We need to mark it as escaping. Note however that this
                // doesn't need to trigger a revisit of the loop: within the loop, 1)
                // any decisions make on the fact that {backedge_alloc} can be elided
                // still holds since it only escapes after the loop and 2) we never make
                // decisions based on the inputs of Phis, so the fact that the backedge
                // of {phi} is now escaping doesn't invalidate any decision made in the
                // loop.
                EscapeAnalysisData::mark_as_escaped((*this).data, backedge_alloc);
            }
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_4::<*const PrintNode>(TraceLogger::shl_i8::<3>(TraceLogger::shl::<i32>(TraceLogger::shl_i8::<2>(TraceLogger::shl_i8::<5>(TraceLogger::shl_4::<*const PrintNode>(TraceLogger::shl_i8::<3>(TraceLogger::shl::<i32>(TraceLogger::shl_i8::<2>(TraceLogger::shl_i8::<11>(TraceLogger::shl_4::<*const PrintNode>(TraceLogger::shl_i8::<3>(TraceLogger::shl::<i32>(TraceLogger::shl_i8::<2>(TraceLogger::shl_i8::<32>(TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")), rt::literal(b">> Updating loop phi backedge: \0")), rt::literal(b"n\0")), MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (**phi).base.base)), rt::literal(b": \0")), &PrintNode::new(&raw const (**phi).base.base, false, false)), rt::literal(b" backedge \0")), rt::literal(b"n\0")), MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*Phi::backedge(*phi)).base.base)), rt::literal(b": \0")), &PrintNode::new(&raw const (*Phi::backedge(*phi)).base.base, false, false)), rt::literal(b" -> \0")), rt::literal(b"n\0")), MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*backedge_val).base.base)), rt::literal(b": \0")), &PrintNode::new(&raw const (*backedge_val).base.base, false, false));
                }
            }
            NodeBase::change_input(&raw mut (**phi).base.base, Phi::backedge_index(*phi), backedge_val);
        }
        SnapshotTableObjectField::seal_2(Self::field_values(this));
    }

    /// Invalidates any candidate that flows into a loop phi. This might trigger a
    /// loop revisit via has_escaped_candidate if the allocation was defined
    /// outside the current loop.
    /// TODO(dmercadier): try to merge objects in that case, instead of
    /// marking them as escaping.
    #[inline]
    pub unsafe fn mark_escaping_loop_phi_backedges(this: *mut Self, loop_header: *mut BasicBlock) {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<29>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"MarkEscapingLoopPhiBackedges\0"),
                );
            }
        }
        if !BasicBlock::has_phi(loop_header) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<10>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> no phis\0"),
                    );
                }
            }
            return;
        }
        let range = BasicBlock::phis(loop_header);
        let mut begin = <ThreadedListBase<Phi>>::begin(range);
        let end = <ThreadedListBase<Phi>>::end(range);
        while !begin.eq(end) {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
            let alloc_ = EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, Phi::backedge(phi), -1);
            if !alloc_.is_null() {
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<13>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<11>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"> Marking \0"),
                                ),
                                MaglevGraphLabeller::node_id(
                                    Self::labeller(this),
                                    &raw const (*alloc_).base.base.base.base.base.base,
                                ),
                            ),
                            rt::literal(b" as escaping\0"),
                        );
                    }
                }
                EscapeAnalysisData::mark_as_escaped((*this).data, alloc_);
            }
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn process(
        this: *mut Self,
        mut node: *mut InlinedAllocation,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let current_loop =
            (*ZoneVector::<EscapeAnalysisDataLoopHeader>::back(&raw mut (*(*this).data).loop_stack)).header;
        *RawHashMapInlinedAllocationBasicBlock::index_ptr_ref(
            &raw mut (*(*this).data).alloc_definition_loop.base.base,
            &raw mut node,
        ) = current_loop;
        CandidateAnalyzer::process(this as *mut CandidateAnalyzer, node, state)
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        state: *const ProcessingState,
    ) -> ProcessResult {
        CandidateAnalyzer::process_assert_escape_analysis_elided(this as *mut CandidateAnalyzer, node, state)
    }

    /// Phis don't go through the generic NodeT overload below because we don't
    /// want to create new snapshots for each Phi, because this will prevent using
    /// GetPredecessorAt, which we need in order to update Phi inputs that depend
    /// on elided values in predecessors.
    #[inline]
    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        CandidateAnalyzer::process_phi_(this as *mut CandidateAnalyzer, node, state)
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        RawHashSetNodeBase: FindOrPrepareInsertSmall<*mut NodeT, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>,
        HashElementHashEqHash_22: container_memory::Call<*mut NodeT, *mut NodeT>,
        FunctionRef_4: New<
                *mut HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
                HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
            >,
        EqualElement<*mut NodeT, HashEqEq<*mut NodeBase>>: Call_2<
                *mut NodeBase,
                *const *mut NodeBase,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                bool,
                *mut NodeBase,
                *const *mut NodeBase,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
        *mut PairNodeBasePtr: ConstructAt<
                *mut NodeT,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                *mut *mut NodeT,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            > + ConstructAt<
                *mut NodeT,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                *mut *mut NodeT,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
    {
        // We're recording a new snapshot for every node so that the Elider can know
        // the current value of any elided field at any point.
        // TODO(dmercadier): this is recording more snapshots than we strictly need
        // to, given that we only need snapshots for:
        //
        //   - deopting nodes, to be able to patch the DeoptFrame.
        //
        //   - stores and loads to be able to figure out if their base has been
        //     elided, in which case we'll remove them (stores) or replace them with
        //     identities to the current field value (loads).
        //
        // For all other nodes, we shouldn't need a snapshot.
        if !SnapshotTableObjectField::is_sealed(Self::field_values(this)) {
            let mut snapshot = SnapshotTableObjectField::seal_2(Self::field_values(this));
            RawHashMapNodeBase::insert_or_assign::<*mut NodeT>(
                &raw mut (*Self::snapshots(this)).base.base,
                &raw mut node,
                &raw mut snapshot,
            );
            SnapshotTableObjectField::start_new_snapshot_snapshot_table_snapshot(
                Self::field_values(this),
                snapshot,
                &NoChangeCallback { _empty: 0 },
            );
        }
        CandidateAnalyzer::process_node::<NodeT>(this as *mut CandidateAnalyzer, node, state)
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        RawHashSetNodeBase: FindOrPrepareInsertSmall<*mut NodeT, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>,
        HashElementHashEqHash_22: container_memory::Call<*mut NodeT, *mut NodeT>,
        FunctionRef_4: New<
                *mut HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
                HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
            >,
        EqualElement<*mut NodeT, HashEqEq<*mut NodeBase>>: Call_2<
                *mut NodeBase,
                *const *mut NodeBase,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                bool,
                *mut NodeBase,
                *const *mut NodeBase,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
        *mut PairNodeBasePtr: ConstructAt<
                *mut NodeT,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                *mut *mut NodeT,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            > + ConstructAt<
                *mut NodeT,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                *mut *mut NodeT,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
        CandidateAnalyzer: Process<NodeT>,
    {
        // We're recording a new snapshot for every node so that the Elider can know
        // the current value of any elided field at any point.
        // TODO(dmercadier): this is recording more snapshots than we strictly need
        // to, given that we only need snapshots for:
        //
        //   - deopting nodes, to be able to patch the DeoptFrame.
        //
        //   - stores and loads to be able to figure out if their base has been
        //     elided, in which case we'll remove them (stores) or replace them with
        //     identities to the current field value (loads).
        //
        // For all other nodes, we shouldn't need a snapshot.
        if !SnapshotTableObjectField::is_sealed(Self::field_values(this)) {
            let mut snapshot = SnapshotTableObjectField::seal_2(Self::field_values(this));
            RawHashMapNodeBase::insert_or_assign::<*mut NodeT>(
                &raw mut (*Self::snapshots(this)).base.base,
                &raw mut node,
                &raw mut snapshot,
            );
            SnapshotTableObjectField::start_new_snapshot_snapshot_table_snapshot(
                Self::field_values(this),
                snapshot,
                &NoChangeCallback { _empty: 0 },
            );
        }
        <CandidateAnalyzer as Process<NodeT>>::process(this as *mut CandidateAnalyzer, node, state)
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(
        this: *mut Self,
        mut node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        RawHashSetNodeBase: FindOrPrepareInsertSmall<*mut NodeT, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>,
        HashElementHashEqHash_22: container_memory::Call<*mut NodeT, *mut NodeT>,
        FunctionRef_4: New<
                *mut HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
                HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
            >,
        EqualElement<*mut NodeT, HashEqEq<*mut NodeBase>>: Call_2<
                *mut NodeBase,
                *const *mut NodeBase,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                bool,
                *mut NodeBase,
                *const *mut NodeBase,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
        *mut PairNodeBasePtr: ConstructAt<
                *mut NodeT,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                *mut *mut NodeT,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            > + ConstructAt<
                *mut NodeT,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                *mut *mut NodeT,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
    {
        // We're recording a new snapshot for every node so that the Elider can know
        // the current value of any elided field at any point.
        // TODO(dmercadier): this is recording more snapshots than we strictly need
        // to, given that we only need snapshots for:
        //
        //   - deopting nodes, to be able to patch the DeoptFrame.
        //
        //   - stores and loads to be able to figure out if their base has been
        //     elided, in which case we'll remove them (stores) or replace them with
        //     identities to the current field value (loads).
        //
        // For all other nodes, we shouldn't need a snapshot.
        if !SnapshotTableObjectField::is_sealed(Self::field_values(this)) {
            let mut snapshot = SnapshotTableObjectField::seal_2(Self::field_values(this));
            RawHashMapNodeBase::insert_or_assign::<*mut NodeT>(
                &raw mut (*Self::snapshots(this)).base.base,
                &raw mut node,
                &raw mut snapshot,
            );
            SnapshotTableObjectField::start_new_snapshot_snapshot_table_snapshot(
                Self::field_values(this),
                snapshot,
                &NoChangeCallback { _empty: 0 },
            );
        }
        CandidateAnalyzer::process_node_2::<NodeT>(this as *mut CandidateAnalyzer, node, state)
    }

    #[inline]
    pub unsafe fn register_new_phi(
        this: *mut Self,
        phi: *mut Phi,
        mut block: *mut BasicBlock,
        key: SnapshotTableKeyObjectField,
    ) {
        let pair { first: it, second: inserted } = RawHashMapBasicBlockPhi::try_emplace_basic_block(
            &raw mut (*Self::new_phis(this)).base.base,
            &raw mut block,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        if inserted {
            (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi::arrow(&raw const it)).second =
                Zone::make::<ZoneVectorPhi>(Self::zone(this), ZoneVectorPhi::new(Self::zone(this)));
        }
        ZoneVectorPhi::push_back_move_3(
            (*RawHashSetIteratorBasicBlockPtrFlatHashMapPolicyPhi::arrow(&raw const it)).second,
            &mut pair::<*mut Phi, SnapshotTableKeyObjectField>::with_u1(phi, key),
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*(*this).data).zone }

    #[inline]
    pub unsafe fn field_values(this: *mut Self) -> *mut SnapshotTableObjectField {
        &raw mut (*(*this).data).field_values
    }

    #[inline]
    pub unsafe fn snapshots(this: *mut Self) -> *mut ZoneAbslFlatHashMapSnapshotTableSnapshot {
        &raw mut (*(*this).data).snapshots
    }

    #[inline]
    pub unsafe fn new_phis(this: *mut Self) -> *mut ZoneAbslFlatHashMapPhiPtrPairZoneVectorPtr {
        &raw mut (*(*this).data).new_phis
    }

    #[inline]
    pub unsafe fn labeller(this: *mut Self) -> *mut MaglevGraphLabeller { EscapeAnalysisData::labeller((*this).data) }
}

impl Construct<EscapeAnalysisData> for FieldValuesTracker {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) { FieldValuesTracker::construct(this, data) }
}

impl PreProcessBasicBlock for FieldValuesTracker {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        FieldValuesTracker::pre_process_basic_block(this, block)
    }
}

impl maglev_code_generator::Call_2 for FieldValuesTrackerCreateSnapshotForClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, pred: *mut BasicBlock) {
        FieldValuesTrackerCreateSnapshotForClosure_2::call(this, pred)
    }
}

impl PostProcessBasicBlock for FieldValuesTracker {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        FieldValuesTracker::post_process_basic_block(this, block)
    }
}

impl Process_3 for FieldValuesTracker {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Phi, state: *const ProcessingState) -> ProcessResult {
        FieldValuesTracker::process_phi(this, node, state)
    }
}

impl<NodeT: Copy> turbolev_graph_builder::Process_3<NodeT, ()> for FieldValuesTracker
where
    RawHashSetNodeBase: FindOrPrepareInsertSmall<*mut NodeT, MapSlotTypeSnapshotTableSnapshotNodeBase, ()>,
    HashElementHashEqHash_22: container_memory::Call<*mut NodeT, *mut NodeT>,
    FunctionRef_4: New<
            *mut HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
            HashKey<HashEqHash<*mut NodeBase>, *mut NodeT, true, 0>,
        >,
    EqualElement<*mut NodeT, HashEqEq<*mut NodeBase>>: Call_2<
            *mut NodeBase,
            *const *mut NodeBase,
            SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            bool,
            *mut NodeBase,
            *const *mut NodeBase,
            *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        >,
    *mut PairNodeBasePtr: ConstructAt<
            *mut NodeT,
            SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            *mut *mut NodeT,
            *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        > + ConstructAt<
            *mut NodeT,
            SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            *mut *mut NodeT,
            *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        >,
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        FieldValuesTracker::process_node::<NodeT>(this, node, state)
    }
}

impl EscapeAnalysis {
    /// Iterate the graph forward, tracking every field of each candidate to
    /// determine if they can be elided or not.
    pub unsafe fn analyze_candidates(this: *mut Self) {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<34>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"EscapeAnalysis::AnalyzeCandidates\0"),
                );
            }
        }
        // Running a very quick pre-pass over the graph to spot candidates that
        // definitely escape and that thus don't need to be tracked. This makes the
        // main analysis faster and in some cases we can even just not run the main
        // analysis at all because the pre-pass will figure out that all candidates
        // actually escape.
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<23>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"Running the prepass...\0"),
                );
            }
        }
        // TODO(dmercadier): we should run the PrePass with the last processor before
        // Escape Analysis to save time. To do so, it would be nice if the PrePass
        // didn't need the EscapeAnalysisData. We can achieve this by not relying on
        // `data.candidates` but instead use the has_escaped bit of InlinedAllocation.
        rt::object!(
            GraphProcessor<AnalyzerPrePass>,
            prepass = GraphProcessor::<AnalyzerPrePass>::construct::<EscapeAnalysisData>(&raw mut (*this).data)
        );
        GraphProcessor::<AnalyzerPrePass>::process_graph_graph(prepass, (*this).data.graph);
        if !Self::has_elidable_candidates(this) {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<51>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> No candidates after the pre-pass; stopping here.\0"),
                    );
                }
            }
            return;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<29>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"Running the main analysis...\0"),
                );
            }
        }
        rt::object!(
            GraphProcessor<FieldValuesTracker>,
            main_analysis =
                GraphProcessor::<FieldValuesTracker>::construct::<EscapeAnalysisData>(&raw mut (*this).data)
        );
        GraphProcessor::<FieldValuesTracker>::process_graph_graph(main_analysis, (*this).data.graph);
        // Sanity check: {loop_stack} should be empty (except for its dummy initial
        // input), since for each loop we should have pushed once at the beginning and
        // popped once at the end.
    }

    /// Returns true if any elidable candidate is recorded in {data}.
    pub unsafe fn has_elidable_candidates(this: *const Self) -> bool {
        if (*this).data.has_exception_handler {
            return false;
        }
        let mut begin = RawHashSetInlinedAllocationCandidateStatus::begin_const::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw const (*this).data.candidates.base.base.base);
        let end = RawHashSetInlinedAllocationCandidateStatus::end_const::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw const (*this).data.candidates.base.base.base);
        while ne_const_iterator::<
            FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
            HashEqHash<*mut InlinedAllocation>,
            HashEqEq<*mut InlinedAllocation>,
            pair<*mut InlinedAllocation, CandidateStatus>,
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw const begin, &raw const end)
        {
            let candidate = *RawHashSetConstIteratorInlinedAllocation::deref(&raw const begin);
            if !matches!(candidate.second, CandidateStatus::CannotElide) {
                return true;
            }
            RawHashSetConstIteratorInlinedAllocation::inc(&raw mut begin);
        }
        false
    }
}

/// Updating DeoptFrames is done by the DeoptFrameUpdater rather than by the
/// Elider in order to make it hard to forget to update the DeoptFrame of a given
/// node: the Elider has a lot of Process overloads for various node types, and
/// so it would be easy to forget to update a DeoptFrame in one of those
/// overloads. By contrast, the DeoptFrameUpdater only has a single Process
/// method, which just updates DeoptFrames, and so it's not possible to forget to
/// process a given node type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptFrameUpdater {
    pub data: *mut EscapeAnalysisData,
    pub tracer: Tracer,
}

impl DeoptFrameUpdater {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).data = (*p1).data;
        Tracer::construct_move(&raw mut (*this).tracer, &raw mut (*p1).tracer);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tracer::destroy(&raw mut (*this).tracer); }
}

impl ConstructMove for DeoptFrameUpdater {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { DeoptFrameUpdater::construct_move(this, p1) }
}

impl maglev_post_hoc_optimizations_processors::Destroy for DeoptFrameUpdater {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DeoptFrameUpdater::destroy(this) }
}

impl DeoptFrameUpdater {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) {
        (*this).data = data;
        Tracer::construct(&raw mut (*this).tracer, (*data).compilation_info);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<28>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> Will UpdateEagerDeoptInfo\0"),
                );
            }
        }
        Self::update_eager_deopt_info::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<28>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> Will UpdateEagerDeoptInfo\0"),
                );
            }
        }
        Self::update_eager_deopt_info::<NodeT>(this, node);
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<27>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> Will UpdateLazyDeoptInfo\0"),
                );
            }
        }
        Self::update_lazy_deopt_info::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<27>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> Will UpdateLazyDeoptInfo\0"),
                );
            }
        }
        Self::update_lazy_deopt_info::<NodeT>(this, node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_eager_deopt_info<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        let new_frame_state = deep_clone(
            DeoptInfo::top_frame(NodeBase::eager_deopt_info(node as *mut NodeBase) as *mut DeoptInfo),
            Self::zone(this),
        );
        NodeBase::set_eager_deopt_info(
            node as *mut NodeBase,
            Self::zone(this),
            new_frame_state,
            *DeoptInfo::feedback_to_update(NodeBase::eager_deopt_info(node as *mut NodeBase) as *const DeoptInfo),
        );
        Self::update_deopt_frame(this, new_frame_state);
    }

    #[inline]
    pub unsafe fn update_lazy_deopt_info<NodeT: Copy>(this: *mut Self, node: *mut NodeT) {
        let new_frame_state = deep_clone(
            DeoptInfo::top_frame(NodeBase::lazy_deopt_info(node as *mut NodeBase) as *mut DeoptInfo),
            Self::zone(this),
        );
        NodeBase::set_lazy_deopt_info(
            node as *mut NodeBase,
            Self::zone(this),
            new_frame_state,
            LazyDeoptInfo::result_location(NodeBase::lazy_deopt_info(node as *mut NodeBase)),
            LazyDeoptInfo::result_size(NodeBase::lazy_deopt_info(node as *mut NodeBase)),
            *DeoptInfo::feedback_to_update(NodeBase::lazy_deopt_info(node as *mut NodeBase) as *const DeoptInfo),
        );
        Self::update_deopt_frame(this, new_frame_state);
    }

    #[inline]
    pub unsafe fn update_deopt_frame(this: *mut Self, frame: *mut DeoptFrame) {
        // TODO(dmercadier): We should only compute the current state of
        // VirtualObjects that are used in the current DeoptFrame, rather than
        // computing it for all VirtualObjects.
        // TODO(dmercadier): Optimize shared DeoptFrame cloning.
        // Currently, if a DeoptFrame is shared by multiple nodes in the graph,
        // we clone it for every reference. We could instead reuse a previously
        // cloned frame if the state (field values) of the virtual objects inside
        // it has not changed since it was cloned.
        // This is non-trivial because it requires tracking a "version" or "epoch"
        // for virtual object states to detect if any updates occurred between uses.
        let mut virtual_objects = VirtualObjectList::new();
        rt::scoped!(UnorderedMapVirtualObjectValueNode, vobj_map = UnorderedMapVirtualObjectValueNode::new());
        // New VirtualObjects are created in 2 steps: the first one allocates the
        // VirtualObjects and doesn't set any fields, while the second one sets
        // their fields. This is needed to handle recursive (and in particular
        // mutually recursive) objects.

        // Step 1: allocating the virtual object.
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<45>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> UpdateDeoptFrame. Step 1, allocating Vobjs\0"),
                );
            }
        }
        let mut next_id: i32 = 0;
        let range = Self::candidates(this);
        let mut begin = RawHashSetInlinedAllocationCandidateStatus::begin::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw mut (*range).base.base.base);
        let end = RawHashSetInlinedAllocationCandidateStatus::end::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw mut (*range).base.base.base);
        while ne_4::<
            FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
            HashEqHash<*mut InlinedAllocation>,
            HashEqEq<*mut InlinedAllocation>,
            pair<*mut InlinedAllocation, CandidateStatus>,
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw const begin, &raw const end)
        {
            'next: {
                let parts = RawHashSetIteratorInlinedAllocationCandidateStatus::deref(&raw const begin);
                let node = &raw const (*parts).first;
                let status = &raw mut (*parts).second;
                if matches!(*status, CandidateStatus::CannotElide) {
                    break 'next;
                }
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_4::<*const PrintNode>(
                            TraceLogger::shl_i8::<3>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<2>(
                                        TraceLogger::shl_i8::<12>(
                                            TraceLogger::shl::<i32>(
                                                TraceLogger::shl_i8::<7>(
                                                    TraceLogger::shl_i8::<19>(
                                                        t.live(),
                                                        rt::literal(b"[escape-analysis] \0"),
                                                    ),
                                                    rt::literal(b">> id=\0"),
                                                ),
                                                next_id,
                                            ),
                                            rt::literal(b" candidate=\0"),
                                        ),
                                        rt::literal(b"n\0"),
                                    ),
                                    MaglevGraphLabeller::node_id(
                                        Self::labeller(this),
                                        &raw const (**node).base.base.base.base.base.base,
                                    ),
                                ),
                                rt::literal(b": \0"),
                            ),
                            &PrintNode::new(&raw const (**node).base.base.base.base.base.base, false, false),
                        );
                    }
                }
                let existing_vobj = InlinedAllocation::object(*node);
                let mut field_count = VirtualObject::slot_count(existing_vobj);
                let mut object_layout = VirtualObject::object_layout(existing_vobj);
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<2>(
                            TraceLogger::shl::<usize>(
                                TraceLogger::shl_i8::<13>(
                                    TraceLogger::shl::<i32>(
                                        TraceLogger::shl_i8::<17>(
                                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                            rt::literal(b">>> field_count=\0"),
                                        ),
                                        field_count,
                                    ),
                                    rt::literal(b" (byte_size=\0"),
                                ),
                                VirtualObject::size(existing_vobj),
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                let mut slots = Zone::allocate_array::<*mut ValueNode>(Self::zone(this), field_count as usize);
                if !EscapeAnalysisData::has_map_for((*this).data, *node) {
                    // This vobj cannot be live at this point of the program.
                    // TODO(dmercadier): if we only snapshot VirtualObjects that are
                    // required by the current DeoptFrame, we shouldn't need this bailout.
                    break 'next;
                }
                rt::object!(SmallVector<MapRef, 8>, maps = EscapeAnalysisData::get_maps((*this).data, *node));
                let vobj = NodeBase::make_usize_zone::<
                    MapRef,
                    i32,
                    *const ObjectLayout,
                    *mut i32,
                    *mut *mut *mut ValueNode,
                    VirtualObject,
                    *mut MapRef,
                    i32,
                    *mut *const ObjectLayout,
                    *mut i32,
                >(
                    Self::zone(this),
                    0,
                    <SmallVector<MapRef, 8>>::index(maps, 0),
                    &raw mut next_id,
                    &raw mut object_layout,
                    &raw mut field_count,
                    &raw mut slots,
                );
                MaglevGraphLabeller::register_node(Self::labeller(this), vobj as *const NodeBase);
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_ptr::<VirtualObject>(
                            TraceLogger::shl_i8::<15>(
                                TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                rt::literal(b">>> new Vobj: \0"),
                            ),
                            vobj,
                        );
                    }
                }
                next_id = next_id.wrapping_add(1);
                UnorderedMapVirtualObjectValueNode::insert_move(
                    &raw mut vobj_map,
                    &mut pair::<*mut ValueNode, *mut VirtualObject>::with_u1_inlined_allocation(*node, vobj),
                );
            }
            RawHashSetIteratorInlinedAllocationCandidateStatus::inc(&raw mut begin);
        }
        // Step 2: setting the field values.
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<47>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> UpdateDeoptFrame. Step 2: initializing Vobjs\0"),
                );
            }
        }
        let range_2 = Self::candidates(this);
        let mut begin_2 = RawHashSetInlinedAllocationCandidateStatus::begin::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw mut (*range_2).base.base.base);
        let end_2 = RawHashSetInlinedAllocationCandidateStatus::end::<
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw mut (*range_2).base.base.base);
        while ne_4::<
            FlatHashMapPolicy<*mut InlinedAllocation, CandidateStatus>,
            HashEqHash<*mut InlinedAllocation>,
            HashEqEq<*mut InlinedAllocation>,
            pair<*mut InlinedAllocation, CandidateStatus>,
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
        >(&raw const begin_2, &raw const end_2)
        {
            'next: {
                let parts = RawHashSetIteratorInlinedAllocationCandidateStatus::deref(&raw const begin_2);
                let node = &raw const (*parts).first;
                let status = &raw mut (*parts).second;
                if matches!(*status, CandidateStatus::CannotElide) {
                    break 'next;
                }
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_4::<*const PrintNode>(
                            TraceLogger::shl_i8::<3>(
                                TraceLogger::shl::<i32>(
                                    TraceLogger::shl_i8::<2>(
                                        TraceLogger::shl_i8::<12>(
                                            TraceLogger::shl::<i32>(
                                                TraceLogger::shl_i8::<7>(
                                                    TraceLogger::shl_i8::<19>(
                                                        t.live(),
                                                        rt::literal(b"[escape-analysis] \0"),
                                                    ),
                                                    rt::literal(b">> id=\0"),
                                                ),
                                                next_id,
                                            ),
                                            rt::literal(b" candidate=\0"),
                                        ),
                                        rt::literal(b"n\0"),
                                    ),
                                    MaglevGraphLabeller::node_id(
                                        Self::labeller(this),
                                        &raw const (**node).base.base.base.base.base.base,
                                    ),
                                ),
                                rt::literal(b": \0"),
                            ),
                            &PrintNode::new(&raw const (**node).base.base.base.base.base.base, false, false),
                        );
                    }
                }
                if !UnorderedMapVirtualObjectValueNode::contains(
                    &raw const vobj_map,
                    &&raw mut (**node).base.base.base.base,
                ) {
                    break 'next;
                }
                let vobj =
                    *UnorderedMapVirtualObjectValueNode::at(&raw mut vobj_map, &&raw mut (**node).base.base.base.base);
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<13>(
                                TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                rt::literal(b">>> vobj id:\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), vobj as *const NodeBase),
                        );
                    }
                }
                let mut field_count = VirtualObject::slot_count(vobj);
                let mut continue_outer = false;
                for i in 0..field_count {
                    let offset = VirtualObject::field_for_slot(vobj, i).offset;
                    let field_value = EscapeAnalysisData::get((*this).data, *node, offset);
                    if field_value.is_null() {
                        // TODO(dmercadier): if we only snapshot VirtualObjects that are
                        // required by the current DeoptFrame, we shouldn't need this bailout.
                        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer)))
                            .trace_escape_analysis
                            && Tracer::is_enabled(&raw const (*this).tracer)
                        {
                            {
                                rt::temp!(t, TraceLogger);
                                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                                TraceLogger::shl_i8::<44>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b">>>> Skipping this vobj: currently not live\0"),
                                );
                            }
                        }
                        continue_outer = true;
                        break;
                    }
                    if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                        && Tracer::is_enabled(&raw const (*this).tracer)
                    {
                        {
                            rt::temp!(t, TraceLogger);
                            TraceLogger::construct(t.p(), &raw const (*this).tracer);
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<8>(
                                    TraceLogger::shl::<i32>(
                                        TraceLogger::shl_i8::<9>(
                                            TraceLogger::shl::<i32>(
                                                TraceLogger::shl_i8::<13>(
                                                    TraceLogger::shl_i8::<19>(
                                                        t.live(),
                                                        rt::literal(b"[escape-analysis] \0"),
                                                    ),
                                                    rt::literal(b">>> vobj_id=\0"),
                                                ),
                                                MaglevGraphLabeller::node_id(
                                                    Self::labeller(this),
                                                    vobj as *const NodeBase,
                                                ),
                                            ),
                                            rt::literal(b" offset=\0"),
                                        ),
                                        offset,
                                    ),
                                    rt::literal(b" value=\0"),
                                ),
                                MaglevGraphLabeller::node_id(Self::labeller(this), &raw const (*field_value).base.base),
                            );
                        }
                    }
                    VirtualObject::set(vobj, offset as u32, field_value);
                }
                if continue_outer {
                    break 'next;
                }
                VirtualObject::set_allocation(vobj, *node);
                // Now that we're sure that {vobj} is alive and we've initialized all of
                // its field, so we can add it to {virtual_objects}.
                VirtualObjectList::add(&raw mut virtual_objects, vobj);
            }
            RawHashSetIteratorInlinedAllocationCandidateStatus::inc(&raw mut begin_2);
        }
        update_virtual_objects(frame, &raw mut virtual_objects);
        update_frame_state(frame, &raw const vobj_map, (*this).data);
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*(*this).data).zone }

    #[inline]
    pub unsafe fn candidates(this: *mut Self) -> *mut ZoneAbslFlatHashMapCandidateStatus {
        &raw mut (*(*this).data).candidates
    }

    #[inline]
    pub unsafe fn labeller(this: *mut Self) -> *mut MaglevGraphLabeller { EscapeAnalysisData::labeller((*this).data) }
}

impl rt::Destroy for DeoptFrameUpdater {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptFrameUpdater) { DeoptFrameUpdater::destroy(this) }
}

impl maglev_inlining::PreProcessBasicBlock for DeoptFrameUpdater {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        DeoptFrameUpdater::pre_process_basic_block(this, block)
    }
}

impl maglev_inlining::PostProcessBasicBlock for DeoptFrameUpdater {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        DeoptFrameUpdater::post_process_basic_block(this, block)
    }
}

impl<NodeT: Copy> maglev_post_hoc_optimizations_processors::Process<NodeT, (), ()> for DeoptFrameUpdater {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        DeoptFrameUpdater::process::<NodeT>(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Elider {
    pub data: *mut EscapeAnalysisData,
    pub tracer: Tracer,
}

impl Elider {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).data = (*p1).data;
        Tracer::construct_move(&raw mut (*this).tracer, &raw mut (*p1).tracer);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tracer::destroy(&raw mut (*this).tracer); }
}

impl Destroy_2 for Elider {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Elider::destroy(this) }
}

impl Elider {
    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) {
        (*this).data = data;
        Tracer::construct(&raw mut (*this).tracer, (*data).compilation_info);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        // New phis are only inserted after {block} has been processed so that they
        // aren't visited.

        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl::<u32>(
                    TraceLogger::shl_i8::<23>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"PostProcessBasicBlock \0"),
                    ),
                    BasicBlock::id(block),
                );
            }
        }
        if RawHashSetBasicBlockPtrPairZoneAllocatorPhi::contains::<
            *mut BasicBlock,
            map_slot_type<*mut BasicBlock, *mut ZoneVectorPhi>,
            FlatHashMapPolicyBase,
        >(&raw const (*(*this).data).new_phis.base.base.base, &raw const block)
        {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<21>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> Inserting new phis\0"),
                    );
                }
            }
            let range = *RawHashMapBasicBlockPhi::at::<*mut BasicBlock>(
                &raw mut (*(*this).data).new_phis.base.base,
                &raw const block,
            );
            for at_1 in rt::each(ZoneVectorPhi::begin(range), ZoneVectorPhi::end(range)) {
                let parts = at_1;
                let phi = &raw mut (*parts).first;
                BasicBlock::add_phi(block, *phi);
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut InlinedAllocation, p2: *const ProcessingState) -> ProcessResult {
        if RawHashSetInlinedAllocationCandidateStatus::contains::<
            *mut InlinedAllocation,
            map_slot_type<*mut InlinedAllocation, CandidateStatus>,
            FlatHashMapPolicyBase,
        >(&raw const (*Self::candidates(this)).base.base.base, &raw const node)
            && !matches!(
                *RawHashMapInlinedAllocationCandidateStatus::at::<*mut InlinedAllocation>(
                    &raw mut (*Self::candidates(this)).base.base,
                    &raw const node
                ),
                CandidateStatus::CannotElide
            )
        {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_4::<*const PrintNode>(
                        TraceLogger::shl_i8::<3>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_i8::<9>(
                                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                        rt::literal(b"Eliding \0"),
                                    ),
                                    rt::literal(b"n\0"),
                                ),
                                MaglevGraphLabeller::node_id(
                                    Self::labeller(this),
                                    &raw const (*node).base.base.base.base.base.base,
                                ),
                            ),
                            rt::literal(b": \0"),
                        ),
                        &PrintNode::new(&raw const (*node).base.base.base.base.base.base, false, false),
                    );
                }
            }
            InlinedAllocation::set_elided(node);
            return ProcessResult::Remove;
        } else if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<13>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"NOT eliding \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base.base, false, false),
                );
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn remove_if_elided_base(this: *mut Self, base: *mut ValueNode, node: *mut Node) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        if !EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, base, -1).is_null() {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<40>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> Removing because base has been elided\0"),
                    );
                }
            }
            return ProcessResult::Remove;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<10>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> Keeping\0"),
                );
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(this: *mut Self, node: *mut StoreMap, p2: *const ProcessingState) -> ProcessResult {
        Self::remove_if_elided_base(this, StoreMap::value_input(node).node(), &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(
            this,
            StoreTaggedFieldNoWriteBarrier::object_input(node).node(),
            &raw mut (*node).base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(
            this,
            StoreTaggedFieldWithWriteBarrier::object_input(node).node(),
            &raw mut (*node).base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(
            this,
            StoreFixedArrayElementNoWriteBarrier::elements_input(node).node(),
            &raw mut (*node).base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(
            this,
            StoreFixedArrayElementWithWriteBarrier::elements_input(node).node(),
            &raw mut (*node).base.base.base.base,
        )
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(this, StoreFixedDoubleArrayElementT::<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>::elements_input(node as *mut StoreFixedDoubleArrayElementT<StoreFixedDoubleArrayElement, { ValueRepresentation::Float64 as u8 }>).node(), &raw mut (*node).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn process_store_int32(
        this: *mut Self,
        node: *mut StoreInt32,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(this, StoreInt32::object_input(node).node(), &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn process_store_float64(
        this: *mut Self,
        node: *mut StoreFloat64,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::remove_if_elided_base(this, StoreFloat64::object_input(node).node(), &raw mut (*node).base.base.base.base)
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<47>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process AssertEscapeAnalysisElided in Elider: \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(
                                Self::labeller(this),
                                &raw const (*node).base.base.base.base.base,
                            ),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(&raw const (*node).base.base.base.base.base, false, false),
                );
            }
        }
        let input = NodeBase::input(&raw mut (*node).base.base.base.base.base, 0).node();
        if !EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, input, -1).is_null() {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<41>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> Removing because input has been elided\0"),
                    );
                }
            }
            return ProcessResult::Remove;
        }
        fatal!(c"Escape analysis assertion failed: %%AssertEscapeAnalysisElided input escaped or was not elided!")
    }

    #[inline]
    pub unsafe fn process_check_maps<CheckMapsT: Copy>(this: *mut Self, node: *mut CheckMapsT) -> ProcessResult
    where
        CheckMapsT: ReceiverInput,
    {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<9>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Process \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        if !EscapeAnalysisData::try_get_candidate_inlined_allocation(
            (*this).data,
            <CheckMapsT as ReceiverInput>::receiver_input(node).node(),
            -1,
        )
        .is_null()
        {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<54>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> vobj must have the right map, so removing CheckMaps\0"),
                    );
                }
            }
            return ProcessResult::Remove;
        }
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<18>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"> base not elided\0"),
                );
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        base: *mut ValueNode,
        offset: i32,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<17>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"ProcessLoad for \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        let alloc_ = EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, base, -1);
        if !alloc_.is_null() {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_4::<*const PrintNode>(
                        TraceLogger::shl_i8::<3>(
                            TraceLogger::shl::<i32>(
                                TraceLogger::shl_i8::<2>(
                                    TraceLogger::shl_i8::<42>(
                                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                        rt::literal(b"> will remove because base is candidate: \0"),
                                    ),
                                    rt::literal(b"n\0"),
                                ),
                                MaglevGraphLabeller::node_id(
                                    Self::labeller(this),
                                    &raw const (*alloc_).base.base.base.base.base.base,
                                ),
                            ),
                            rt::literal(b": \0"),
                        ),
                        &PrintNode::new(&raw const (*alloc_).base.base.base.base.base.base, false, false),
                    );
                }
            }
            let addr = ObjectField { base: alloc_, offset };
            if !RawHashSetObjectField::contains::<
                ObjectField,
                map_slot_type<ObjectField, SnapshotTableKeyObjectField>,
                FlatHashMapPolicyBase,
            >(&raw const (*Self::keys_mappings(this)).base.base.base, &raw const addr)
            {
                // All fields should be initialized. If this field isn't initialized, it
                // means that this node is unreachable.
                // TODO(dmercadier): emit an Abort and terminate the current block. For
                // now I just replace this unreachable node with an identity to a
                // Constant for simplicity.
                let dummy_cst: *mut ValueNode = match ValueNode::value_representation(node as *const ValueNode) {
                    ValueRepresentation::Tagged => {
                        &raw mut (*Graph::get_smi_constant((*(*this).data).graph, 0)).base.base.base.base
                    }
                    ValueRepresentation::Int32 => Graph::get_int32_constant((*(*this).data).graph, 0) as *mut ValueNode,
                    ValueRepresentation::Uint32 => {
                        Graph::get_uint32_constant((*(*this).data).graph, 0) as *mut ValueNode
                    }
                    ValueRepresentation::Float64 => {
                        &raw mut (*Graph::get_float64_constant((*(*this).data).graph, 0.0)).base.base.base.base
                    }
                    ValueRepresentation::HoleyFloat64 => {
                        &raw mut (*Graph::get_float64_constant((*(*this).data).graph, 0.0)).base.base.base.base
                    }
                    ValueRepresentation::IntPtr => {
                        &raw mut (*Graph::get_int_ptr_constant((*(*this).data).graph, 0)).base.base.base.base
                    }
                    ValueRepresentation::RawPtr | ValueRepresentation::None => unreachable!(),
                };
                NodeBase::overwrite_with_identity_to(node as *mut NodeBase, dummy_cst);
                return ProcessResult::Revisit;
            }
            let key = *RawHashMapObjectField::at::<ObjectField>(
                &raw mut (*Self::keys_mappings(this)).base.base,
                &raw const addr,
            );
            let replacement = EscapeAnalysisData::get_field_value((*this).data, key);
            if replacement.is_null()
                || ValueNode::value_representation(replacement)
                    != ValueNode::value_representation(node as *const ValueNode)
            {
                // We have to be in unreachable code. Replacing by a DeadValue node
                // instead to avoid mismatches in the graph.
                // Note that this may sound a  bit risky: the mismatch could be because
                // of a bug in the escape analysis. However, even if this is the case,
                // inserting a DeadValue will lead to a reliable crash during compiling
                // (it it reaches the Turbolev graph builder) or at runtime (if it
                // reaches the MaglevGraphOptimizer, which will replace it by an
                // Unreachable).
                NodeBase::overwrite_with_with_new_opcode(
                    node as *mut NodeBase,
                    Opcode::DeadValue,
                    optional_2::<OpProperties, OptionalMoveBaseOpProperties>::from_v_move(
                        OpProperties::for_value_representation(ValueNode::value_representation(
                            node as *const ValueNode,
                        )),
                    ),
                );
                return ProcessResult::Revisit;
            }
            if !Self::is_still_in_the_graph(this, replacement) {
                // {replacement} isn't in the graph anymore, so we don't overwrite the
                // current node with an Identity to it. It might be tempting to kill the
                // current node (with a ClearInput and OverwriteWith<Dead>), but this
                // would lead to issues down the line since it can still have uses that
                // will want to inspect it to know what to do (for instance, if it's
                // used in an AssumeMap, the AssumeMap will look at what this node is in
                // order to know if it should be elided or not).
                if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                    && Tracer::is_enabled(&raw const (*this).tracer)
                {
                    {
                        rt::temp!(t, TraceLogger);
                        TraceLogger::construct(t.p(), &raw const (*this).tracer);
                        TraceLogger::shl_i8::<20>(
                            TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                            rt::literal(b"> Actually removing\0"),
                        );
                    }
                }
                return ProcessResult::Remove;
            }
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<28>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> overwriting with Identity\0"),
                    );
                }
            }
            NodeBase::overwrite_with_identity(node as *mut NodeBase);
            NodeBase::change_input(node as *mut NodeBase, 0, replacement);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<32>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Nothing to do for regular node \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node as *const NodeBase),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node as *const NodeBase, false, false),
                );
            }
        }
        // TODO(dmercadier): it would be nice to clear unused nodes, but it's not
        // necessarily trivial, since for instance a HeapConstant could be unused
        // when processed in the Process(HeapConstant*) call but then we could add a
        // use for it when emitting a FrameState later on (if it's a Map for
        // instance).

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_(
        this: *mut Self,
        node: *mut CheckMaps,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMaps>(this, node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        this: *mut Self,
        node: *mut CheckMapsWithMigration,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMapsWithMigration>(this, node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_check_maps::<CheckMapsWithMigrationAndDeopt>(this, node)
    }

    #[inline]
    pub unsafe fn process_assume_map(
        this: *mut Self,
        node: *mut AssumeMap,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        if !EscapeAnalysisData::try_get_candidate_inlined_allocation(
            (*this).data,
            AssumeMap::object_input(node).node(),
            -1,
        )
        .is_null()
        {
            if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
                && Tracer::is_enabled(&raw const (*this).tracer)
            {
                {
                    rt::temp!(t, TraceLogger);
                    TraceLogger::construct(t.p(), &raw const (*this).tracer);
                    TraceLogger::shl_i8::<49>(
                        TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                        rt::literal(b"> Input has been removed, so removing AssumeMaps\0"),
                    );
                }
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        this: *mut Self,
        node: *mut LoadTaggedField,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_load::<LoadTaggedField>(
            this,
            node,
            LoadTaggedField::value_input(node).node(),
            LoadTaggedField::offset(node),
        )
    }

    #[inline]
    pub unsafe fn process_load_float64(
        this: *mut Self,
        node: *mut LoadFloat64,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::process_load::<LoadFloat64>(this, node, LoadFloat64::value_input(node).node(), LoadFloat64::offset(node))
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let cst = NodeBase::try_cast::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(
            &raw mut (*LoadFixedDoubleArrayElement::index_input(node).node()).base.base,
        );
        if !cst.is_null() {
            let offset = <PrimitiveArrayBase<FixedDoubleArray, f64>>::offset_of_element_at_fixed_double_array(
                Int32Constant::value(cst),
            );
            return Self::process_load::<LoadFixedDoubleArrayElement>(
                this,
                node,
                LoadFixedDoubleArrayElement::elements_input(node).node(),
                offset,
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // This overload doesn't do anything special but is needed in order to keep
        // the overloads in sync with the CandidateAnalyzer.
        Self::process_node_node_base(this, &raw mut (*node).base.base.base.base.base.base, state)
    }

    #[inline]
    pub unsafe fn is_still_in_the_graph(this: *mut Self, node: *mut ValueNode) -> bool {
        if !EscapeAnalysisData::try_get_candidate_inlined_allocation((*this).data, node, -1).is_null() {
            // Elided InlinedAllocations are removed from the graph.
            return false;
        }
        // All other ValueNodes stay in the graph, including Loads from elided
        // InlinedAllocations, which are overwritten by Identity.
        true
    }

    /// We constant-fold BranchIfReferenceEqual if either its left or right input
    /// is an elided object.
    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        this: *mut Self,
        node: *mut BranchIfReferenceEqual,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        let left_alloc = EscapeAnalysisData::try_get_candidate_inlined_allocation(
            (*this).data,
            BranchIfReferenceEqual::left_input(node).node(),
            -1,
        );
        let right_alloc = EscapeAnalysisData::try_get_candidate_inlined_allocation(
            (*this).data,
            BranchIfReferenceEqual::right_input(node).node(),
            -1,
        );
        if left_alloc.is_null() && right_alloc.is_null() {
            return ProcessResult::Continue;
        }
        // TODO(dmercadier): when folding this branch, we should also mark the
        // non-taken side as Unreachable (eg, by calling remove_predecessor_following
        // and set_may_have_unreachable_blocks).
        let target: *mut BasicBlock = if !left_alloc.is_null() && !right_alloc.is_null() {
            // Both left and right inputs were elided, checking if they are the same
            // object or not.
            if left_alloc == right_alloc {
                BranchControlNode::if_true(&raw const (*node).base.base.base.base)
            } else {
                BranchControlNode::if_false(&raw const (*node).base.base.base.base)
            }
        } else {
            // Only one input was elided ==> they can't be the same object.
            BranchControlNode::if_false(&raw const (*node).base.base.base.base)
        };
        NodeBase::overwrite_with::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>(
            &raw mut (*node).base.base.base.base.base.base.base,
        );
        UnconditionalControlNode::set_target(
            NodeBase::cast::<Jump>(&raw mut (*node).base.base.base.base.base.base.base)
                as *mut UnconditionalControlNode,
            target,
        );
        ProcessResult::Revisit
    }

    #[inline]
    pub unsafe fn process_phi(this: *mut Self, phi: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        // Nothing to do since we don't elide nodes that flow into Phis (yet).
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_4::<*const PrintNode>(
                    TraceLogger::shl_i8::<3>(
                        TraceLogger::shl::<i32>(
                            TraceLogger::shl_i8::<2>(
                                TraceLogger::shl_i8::<32>(
                                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                                    rt::literal(b"Nothing to do for regular node \0"),
                                ),
                                rt::literal(b"n\0"),
                            ),
                            MaglevGraphLabeller::node_id(Self::labeller(this), node),
                        ),
                        rt::literal(b": \0"),
                    ),
                    &PrintNode::new(node, false, false),
                );
            }
        }
        // TODO(dmercadier): it would be nice to clear unused nodes, but it's not
        // necessarily trivial, since for instance a HeapConstant could be unused
        // when processed in the Process(HeapConstant*) call but then we could add a
        // use for it when emitting a FrameState later on (if it's a Map for
        // instance).

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn candidates(this: *mut Self) -> *mut ZoneAbslFlatHashMapCandidateStatus {
        &raw mut (*(*this).data).candidates
    }

    #[inline]
    pub unsafe fn keys_mappings(this: *mut Self) -> *mut ZoneAbslFlatHashMapKey {
        &raw mut (*(*this).data).keys_mappings
    }

    #[inline]
    pub unsafe fn labeller(this: *mut Self) -> *mut MaglevGraphLabeller { EscapeAnalysisData::labeller((*this).data) }
}

impl rt::Destroy for Elider {
    #[inline(always)]
    unsafe fn destroy(this: *mut Elider) { Elider::destroy(this) }
}

impl maglev_inlining::PreProcessBasicBlock for Elider {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        Elider::pre_process_basic_block(this, block)
    }
}

impl maglev_inlining::PostProcessBasicBlock for Elider {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        Elider::post_process_basic_block(this, block)
    }
}

impl maglev_inlining::Process<InlinedAllocation> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut InlinedAllocation, p2: *const ProcessingState) -> ProcessResult {
        Elider::process(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreMap> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreMap, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_store_map(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreTaggedFieldNoWriteBarrier> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_store_tagged_field_no_write_barrier(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreTaggedFieldWithWriteBarrier> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_store_tagged_field_with_write_barrier(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreFixedArrayElementNoWriteBarrier> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementNoWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_store_fixed_array_element_no_write_barrier(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreFixedArrayElementWithWriteBarrier> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedArrayElementWithWriteBarrier,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_store_fixed_array_element_with_write_barrier(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreFixedDoubleArrayElement> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_store_fixed_double_array_element(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreInt32> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreInt32, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_store_int32(this, node, p2)
    }
}

impl maglev_inlining::Process<StoreFloat64> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut StoreFloat64, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_store_float64(this, node, p2)
    }
}

impl maglev_inlining::Process<AssertEscapeAnalysisElided> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_assert_escape_analysis_elided(this, node, p2)
    }
}

pub trait Process_2<T>: Sized {
    unsafe fn process(this: *mut Elider, node: *mut T, p2: *const ProcessingState) -> ProcessResult;
}

impl Process_2<CheckMaps> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMaps, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_check_maps_(this, node, p2)
    }
}

impl Process_2<CheckMapsWithMigration> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut CheckMapsWithMigration, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_check_maps_with_migration(this, node, p2)
    }
}

impl Process_2<CheckMapsWithMigrationAndDeopt> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_check_maps_with_migration_and_deopt(this, node, p2)
    }
}

impl maglev_inlining::Process<AssumeMap> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut AssumeMap, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_assume_map(this, node, p2)
    }
}

impl maglev_inlining::Process<LoadTaggedField> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadTaggedField, state: *const ProcessingState) -> ProcessResult {
        Elider::process_load_tagged_field(this, node, state)
    }
}

impl maglev_inlining::Process<LoadFloat64> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut LoadFloat64, state: *const ProcessingState) -> ProcessResult {
        Elider::process_load_float64(this, node, state)
    }
}

impl maglev_inlining::Process<LoadFixedDoubleArrayElement> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_load_fixed_double_array_element(this, node, state)
    }
}

impl maglev_inlining::Process<LoadFixedArrayElement> for Elider {
    #[inline(always)]
    unsafe fn process(
        this: *mut Self,
        node: *mut LoadFixedArrayElement,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Elider::process_load_fixed_array_element(this, node, state)
    }
}

impl maglev_inlining::Process<BranchIfReferenceEqual> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut BranchIfReferenceEqual, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_branch_if_reference_equal(this, node, p2)
    }
}

impl maglev_inlining::Process<Phi> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, phi: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        Elider::process_phi(this, phi, p2)
    }
}

impl<NodeT: Copy> Process_21<NodeT, (), ()> for Elider {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        Elider::process_node::<NodeT>(this, node, state)
    }
}

/// The main part of the eliding is done by the Elider processor, but it's called
/// through EliderWrapper which takes care of opening and closing memory
/// snapshots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesRestorer {
    pub data: *mut EscapeAnalysisData,
    pub tracer: Tracer,
}

impl FieldValuesRestorer {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).data = (*p1).data;
        Tracer::construct_move(&raw mut (*this).tracer, &raw mut (*p1).tracer);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Tracer::destroy(&raw mut (*this).tracer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut EscapeAnalysisData) {
        (*this).data = data;
        Tracer::construct(&raw mut (*this).tracer, (*data).compilation_info);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        EqualElement<*mut NodeT, HashEqEq<*mut NodeBase>>: Call_2<
                *mut NodeBase,
                *const *mut NodeBase,
                SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
                bool,
                *mut NodeBase,
                *const *mut NodeBase,
                *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            >,
        HashElementHashEqHash_22: container_memory::Call<*mut NodeT, *mut NodeT>,
    {
        if RawHashSetNodeBase::contains::<*mut NodeT, MapSlotTypeSnapshotTableSnapshotNodeBase, FlatHashMapPolicyBase>(
            &raw const (*Self::snapshots(this)).base.base.base,
            &raw const node,
        ) {
            if !SnapshotTableObjectField::is_sealed(Self::field_values(this)) {
                SnapshotTableObjectField::seal_2(Self::field_values(this));
            }
            let snapshot =
                *RawHashMapNodeBase::at::<*mut NodeT>(&raw mut (*Self::snapshots(this)).base.base, &raw const node);
            SnapshotTableObjectField::start_new_snapshot_snapshot_table_snapshot(
                Self::field_values(this),
                snapshot,
                &NoChangeCallback { _empty: 0 },
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn field_values(this: *mut Self) -> *mut SnapshotTableObjectField {
        &raw mut (*(*this).data).field_values
    }

    #[inline]
    pub unsafe fn snapshots(this: *mut Self) -> *mut ZoneAbslFlatHashMapSnapshotTableSnapshot {
        &raw mut (*(*this).data).snapshots
    }
}

impl rt::Destroy for FieldValuesRestorer {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldValuesRestorer) { FieldValuesRestorer::destroy(this) }
}

impl maglev_inlining::PreProcessBasicBlock for FieldValuesRestorer {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        FieldValuesRestorer::pre_process_basic_block(this, block)
    }
}

impl maglev_inlining::PostProcessBasicBlock for FieldValuesRestorer {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        FieldValuesRestorer::post_process_basic_block(this, block)
    }
}

impl<NodeT: Copy> Process_28<NodeT> for FieldValuesRestorer
where
    EqualElement<*mut NodeT, HashEqEq<*mut NodeBase>>: Call_2<
            *mut NodeBase,
            *const *mut NodeBase,
            SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
            bool,
            *mut NodeBase,
            *const *mut NodeBase,
            *mut SnapshotTableSnapshot<*mut ValueNode, ObjectField>,
        >,
    HashElementHashEqHash_22: container_memory::Call<*mut NodeT, *mut NodeT>,
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        FieldValuesRestorer::process::<NodeT>(this, node, state)
    }
}

impl EscapeAnalysis {
    /// Actually does the eliding of objects that can be escape-analyzed away.
    pub unsafe fn elide_candidates(this: *mut Self) {
        if (*MaglevCompilationInfo::flags(Tracer::info(&raw const (*this).tracer))).trace_escape_analysis
            && Tracer::is_enabled(&raw const (*this).tracer)
        {
            {
                rt::temp!(t, TraceLogger);
                TraceLogger::construct(t.p(), &raw const (*this).tracer);
                TraceLogger::shl_i8::<34>(
                    TraceLogger::shl_i8::<19>(t.live(), rt::literal(b"[escape-analysis] \0")),
                    rt::literal(b"\n\nEscapeAnalysis::ElideCandidates\0"),
                );
            }
        }
        // This phase will update some deopt frames, thus rendering the recorded deopt
        // frames in the graph stale. We thus clear them now.
        // Note that we don't repopulate eager_deopt_top_frames and
        // lazy_deopt_top_frames in the graph since the Turbolev pipeline with this
        // escape analysis will never read this again. In particular,
        // unwrap_deopt_frames (which is the main place where those frames are read)
        // doesn't handle recursive (and mutually recursive) objects, and adding
        // support for this would add a significant cost with no obvious benefits, so
        // we just avoid calling unwrap_deopt_frames.
        // TODO(dmercadier): handle recursive VirtualObjects in unwrap_deopt_frames and
        // start recording DeoptFrames when we create them.
        Graph::clear_recorded_frames((*this).data.graph);
        // The order of the processors in the following GraphMultiProcessor is
        // important:
        //
        //   1. FieldValuesRestorer must be first since it's taking care of restoring
        //      the Snapshots with the right field values for the current node.
        //      Without this, the Elider and DeoptFrameUpdater would update on stale
        //      field values.
        //
        //   2. Elider must be before DeoptFrameUpdater because it could remove nodes,
        //      which would mean that there would be no need to update their
        //      DeoptFrames (and thus no need to process them with the
        //      DeoptFrameUpdater).
        //
        rt::local!(processor, GraphProcessor<NodeMultiProcessorFieldValuesRestorer>);
        {
            rt::temp!(t, FieldValuesRestorer);
            rt::temp!(t_2, Elider);
            rt::temp!(t_3, DeoptFrameUpdater);
            FieldValuesRestorer::construct(t.p(), &raw mut (*this).data);
            GraphProcessor::<NodeMultiProcessorFieldValuesRestorer>::construct_field_values_restorer(
                processor,
                t.live(),
                {
                    Elider::construct(t_2.p(), &raw mut (*this).data);
                    t_2.live()
                },
                {
                    DeoptFrameUpdater::construct(t_3.p(), &raw mut (*this).data);
                    t_3.live()
                },
            );
        }
        let _processor = rt::guard(processor);
        GraphProcessor::<NodeMultiProcessorFieldValuesRestorer>::process_graph_field_values_restorer(
            processor,
            (*this).data.graph,
        );
    }
}

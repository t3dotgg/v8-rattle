// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/turbolev-escape-analysis.cc, src/maglev/turbolev-escape-analysis.h

use crate::lib::iterator;
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{OptionalOpProperties, optional_2};
use crate::lib::ranges::eq_iterator;
use crate::lib::unordered_map::UnorderedMapInlinedAllocation;
use crate::lib::unordered_set::UnorderedSetInlinedAllocation;
use crate::lib::utility::pair;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_not_null, fatal, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::compiler::heap_refs::{MapRef, OptionalJSFunctionRef, eq_object_ref};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable, Key, MaybeSnapshot, NoChangeCallback, SnapshotTableSnapshot,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::{MaglevGraphLabeller, PrintNode};
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, GraphProcessor, New, NodeMultiProcessor3, ProcessCheckMapsWithMigration,
    ProcessLoadTaggedField, ProcessResult, ProcessingState,
};
use crate::src::maglev::maglev_interpreter_frame_state::{CompactInterpreterFrameState, MergePointInterpreterFrameState};
use crate::src::maglev::maglev_ir::{
    AssertEscapeAnalysisElided, AssumeMap, BranchIfReferenceEqual, BuiltinContinuationDeoptFrame, CheckMaps,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, ConstructInvokeStubDeoptFrame, DeoptFrame, FrameType,
    Identity, InlinedAllocation, InlinedArgumentsDeoptFrame, Input, Int32Constant, InterpretedDeoptFrame, Jump,
    JumpLoop, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64, LoadTaggedField, Node, NodeBase,
    ObjectLayout, OpProperties, Opcode, Phi, StoreFixedArrayElementNoWriteBarrier,
    StoreFixedArrayElementWithWriteBarrier, StoreFixedDoubleArrayElement, StoreFloat64, StoreInt32, StoreMap,
    StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier, ValueNode, ValueRepresentation, VirtualObject,
    VirtualObjectList,
};
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, MAX_LENGTH, PrimitiveArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{
    Candidates, ZoneAbslFlatHashMapBasicBlockInlinedAllocation, ZoneAbslFlatHashMapKey,
    ZoneAbslFlatHashMapMaybeSnapshot, ZoneAbslFlatHashMapPhiPair, ZoneAbslFlatHashMapSnapshotTableSnapshot,
    ZoneAbslFlatHashMapValueNodeLoadTaggedField, ZoneAbslFlatHashSetValueNode, ZoneUnorderedMapInlinedAllocation,
    ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetInlinedAllocation, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    CallWithValue, HashKey, MapSlotTypePhi, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmall, RawHashSetBasicBlockInlinedAllocation, RawHashSetCandidateStatus,
    RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot, RawHashSetIteratorInlinedAllocationBasicBlock,
    RawHashSetIteratorInlinedAllocationCandidateStatus, RawHashSetKey, RawHashSetMaybeSnapshot, RawHashSetPhiPair,
    RawHashSetSnapshotTableSnapshot, RawHashSetValueNodeLoadTaggedField, RawHashSetValueNodeValueNodeFlatHashSetPolicy,
    ne, ne_const_iterator, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{
    AbslHashValueWithIdx, HashStateBase, HashWithSeed_2, MixingHashState,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::maglev::maglev_ir::ObjectType};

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
    pub base: Ptr<InlinedAllocation>,
    pub offset: i32,
}

impl ObjectField {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.base == other.base && self.offset == other.offset }
}

#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, mem: Ptr<ObjectField>) -> MixingHashState {
    HashStateBase::combine_with_value_inlined_allocation(h, mem.base, mem.offset.p())
}

rt::forward!(MixingHashState as AbslHashValueWithIdx<ObjectField>: absl_hash_value(h: Self, mem: Ptr<ObjectField>) -> Self = absl_hash_value);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisData {
    pub graph: Ptr<Graph>,
    pub compilation_info: Ptr<MaglevCompilationInfo>,
    pub zone: Ptr<Zone>,
    pub broker: Ptr<JSHeapBroker>,
    pub tracer: Tracer,
    pub candidates: Candidates,
    pub field_values: FieldValuesTable,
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
    pub loaded_values: ZoneAbslFlatHashMapValueNodeLoadTaggedField,
    /// If there is a key `alloc1` with values `{ alloc2, alloc3 }`, then it means
    /// that if `alloc1` cannot be elided, then neither can `alloc2` and `alloc3`.
    pub alloc_dependencies: ZoneUnorderedMapInlinedAllocation,
    /// {new_phis} is a map from BasicBlock to the new phis that need to be
    /// inserted in this basic block. It's populated by CandidateAnalyzer, but phis
    /// are only inserted later by the Elider. {new_phis} also stores the Key so
    /// that FixLoopPhis can find out the backedge value for the new phis.
    pub new_phis: ZoneAbslFlatHashMapPhiPair,
    pub loop_stack: ZoneVector<EscapeAnalysisDataLoopHeader>,
    pub alloc_definition_loop: ZoneAbslFlatHashMapBasicBlockInlinedAllocation,
}

impl EscapeAnalysisData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.alloc_definition_loop.destroy();
        self.new_phis.destroy();
        self.alloc_dependencies.destroy();
        self.loaded_values.destroy();
        self.keys_mappings.destroy();
        self.snapshots.destroy();
        self.field_values.destroy::<16, 16>();
        self.candidates.destroy();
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
    pub header: Ptr<BasicBlock>,
    pub has_escaped_candidate: bool,
}

impl EscapeAnalysisData {
    #[inline]
    pub unsafe fn construct(
        &self,
        graph: Ptr<Graph>,
        compilation_info: Ptr<MaglevCompilationInfo>,
        phase_zone: Ptr<Zone>,
    ) {
        self.m().graph = graph;
        self.m().compilation_info = compilation_info;
        self.m().zone = phase_zone;
        self.m().broker = compilation_info.broker();
        self.m().tracer = Tracer::new(compilation_info);
        self.candidates.construct(phase_zone, 0);
        self.field_values.construct(phase_zone);
        self.m().merged_predecessor_count = 0;
        self.snapshots.construct(phase_zone, 0);
        self.keys_mappings.construct(phase_zone, 0);
        self.m().has_exception_handler = false;
        self.loaded_values.construct(phase_zone, 0);
        self.alloc_dependencies.construct(phase_zone, 0);
        self.new_phis.construct(phase_zone, 0);
        self.m().loop_stack = ZoneVector::<EscapeAnalysisDataLoopHeader>::new(phase_zone);
        self.alloc_definition_loop.construct(phase_zone, 0);
        // We initialize {loop_stack} with a dummy entry so that we don't need
        // special cases when checking if an object is defined within a loop or not.
        self.loop_stack.push_back(Ptr::to(&mut EscapeAnalysisDataLoopHeader {
            header: Ptr::null(),
            has_escaped_candidate: false,
        }));
    }

    #[inline]
    // DCHECK(compilation_info->has_graph_labeller());
    pub unsafe fn labeller(&self) -> Ptr<MaglevGraphLabeller> { self.compilation_info.graph_labeller() }

    #[inline]
    pub unsafe fn resolve_base(&self, input: Input, predecessor_index: i32) -> Ptr<ValueNode> {
        self.resolve_base_value_node(input.node(), predecessor_index)
    }

    #[inline]
    pub unsafe fn resolve_load_base(
        &self,
        base_input: Input,
        offset: i32,
        fallback: Ptr<ValueNode>,
        predecessor_index: i32,
    ) -> Ptr<ValueNode> {
        self.resolve_load_base_value_node(base_input.node(), offset, fallback, predecessor_index)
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
    pub unsafe fn get_field_value(&self, key: Key) -> Ptr<ValueNode> {
        let value = *self.field_values.get(key);
        if !value.is_null() { value.unwrap_identities_mut() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn get_predecessor_field_value(&self, key: Key, predecessor_index: i32) -> Ptr<ValueNode> {
        rt::dcheck!(predecessor_index >= 0);
        let value = *self.field_values.get_predecessor_value(key, predecessor_index);
        if !value.is_null() { value.unwrap_identities_mut() } else { Ptr::null() }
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
    pub unsafe fn destroy(&self) { self.data.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        graph: Ptr<Graph>,
        compilation_info: Ptr<MaglevCompilationInfo>,
        phase_zone: Ptr<Zone>,
    ) {
        self.data.construct(graph, compilation_info, phase_zone);
        self.m().tracer = Tracer::new(compilation_info);
    }
}

impl rt::Destroy for EscapeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysis) { EscapeAnalysis::destroy(&*this) }
}

impl EscapeAnalysisData {
    pub unsafe fn get(&self, base: Ptr<InlinedAllocation>, offset: i32) -> Ptr<ValueNode> {
        rt::dcheck!(base == self.try_get_candidate_inlined_allocation(base.base.base.base.base.p(), -1));
        let addr = ObjectField { base, offset };
        let key = self.try_get_key_for(addr);
        // DCHECK(key.valid());
        self.get_field_value(key)
    }

    pub unsafe fn get_or_create_key(&self, base: Ptr<InlinedAllocation>, offset: i32) -> Key {
        let addr = ObjectField { base, offset };
        let it =
            RawHashSetKey::find_mut::<ObjectField, map_slot_type<ObjectField, Key>, ()>(&self.keys_mappings, addr.p());
        if ne(it.p(), Ptr::to(&mut RawHashSetKey::end_mut::<map_slot_type<ObjectField, Key>>(&self.keys_mappings))) {
            it.arrow().second
        } else {
            let key = self.field_values.new_key_with_initial_value::<16>(addr, Ptr::null());
            RawHashSetKey::insert_move::<map_slot_type<ObjectField, Key>>(
                &self.keys_mappings,
                Ptr::to(&mut pair::with_u1(addr, key)),
            );
            key
        }
    }

    pub unsafe fn get_maps(&self, ret: Ptr<SmallVector<MapRef, 8>>, alloc_: Ptr<InlinedAllocation>) {
        rt::dcheck!(alloc_ == self.try_get_candidate_inlined_allocation(alloc_.base.base.base.base.p(), -1));
        let map_node = self.get(alloc_, offset_of!(HeapObject, map) as i32);
        rt::dcheck!(!map_node.is_null());
        rt::object!(seen = ZoneAbslFlatHashSetValueNode::construct(self.zone, 0));
        ret.construct();
        let _maps = rt::guard(ret);
        rt::object!(SmallVector<Ptr<ValueNode>, 8>, worklist = <SmallVector<Ptr<ValueNode>, 8>>::construct());
        let maybe_push = move |node: Ptr<ValueNode>| {
            // Phis could be self-referencing / mutually recursive, so we need to avoid
            // infinite loops that could be caused by visiting multiple times the same
            // node.
            if RawHashSetValueNodeValueNodeFlatHashSetPolicy::contains::<Ptr<ValueNode>, Ptr<ValueNode>>(
                &*seen,
                node.p(),
            ) {
                return;
            }
            RawHashSetValueNodeValueNodeFlatHashSetPolicy::insert_value(&*seen, node.p());
            worklist.push_back(node);
        };
        maybe_push(map_node);
        while !worklist.empty() {
            let curr = *worklist.back_mut();
            worklist.pop_back(1);
            let maybe_constant = curr.try_get_constant(self.broker);
            if maybe_constant.has_value() {
                // DCHECK(maybe_constant->is_map());
                ret.push_back(Ptr::to(&mut maybe_constant.arrow()).arrow().as_map());
            } else {
                // DCHECK(curr->Is<Phi>());
                let range = curr.inputs_mut();
                let begin = range.begin();
                let end = range.end();
                while !eq_iterator(begin, end) {
                    let input = begin.deref();
                    maybe_push(input.node());
                    begin.inc();
                }
            }
        }
        // TODO(dmercadier): It could be worth to remove duplicates from {maps} (which
        // can happen for instance in a 3-way merge when 2 of the 3 predecessors have
        // the same value for a map).
        core::mem::forget(_maps);
    }

    pub unsafe fn resolve_base_value_node(&self, node: Ptr<ValueNode>, predecessor_index: i32) -> Ptr<ValueNode> {
        match node.opcode() {
            Opcode::LoadTaggedField => {
                let load = (*node).cast_mut::<LoadTaggedField>();
                let it = RawHashSetValueNodeLoadTaggedField::find_mut::<
                    Ptr<LoadTaggedField>,
                    map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>,
                    (),
                >(&self.loaded_values, load.p());
                if ne(
                    it.p(),
                    Ptr::to(&mut RawHashSetValueNodeLoadTaggedField::end_mut::<
                        map_slot_type<Ptr<LoadTaggedField>, Ptr<ValueNode>>,
                    >(&self.loaded_values)),
                ) {
                    return it.arrow().second;
                }
                self.resolve_load_base_value_node(
                    load.value_input().node(),
                    (*load).offset(),
                    load.cast(),
                    predecessor_index,
                )
            }
            Opcode::Identity => self.resolve_base(node.input_mut(0), predecessor_index),
            _ => node,
        }
    }

    pub unsafe fn resolve_load_base_value_node(
        &self,
        base: Ptr<ValueNode>,
        offset: i32,
        fallback: Ptr<ValueNode>,
        predecessor_index: i32,
    ) -> Ptr<ValueNode> {
        let alloc_ = self.try_get_candidate_inlined_allocation(base, predecessor_index);
        if !alloc_.is_null() {
            let addr = ObjectField { base: alloc_, offset };
            let key = self.try_get_key_for(addr);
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
                self.mark_as_escaped(alloc_);
                return fallback;
            }
            // DCHECK(key.valid());
            let val: Ptr<ValueNode> = if predecessor_index == -1 {
                self.get_field_value(key)
            } else {
                self.get_predecessor_field_value(key, predecessor_index)
            };
            if val.is_null() {
                // The key is valid, but the value is nullptr (e.g. because it is
                // uninitialized on this path, or merged to nullptr due to predecessor
                // mismatch). For now, we also just mark {alloc} as escaping when this
                // happens.
                // TODO(dmercadier): We should also avoid marking {alloc} as escaping
                // here. We could insert a special marker in the graph and in the Elider
                // mark this branch as Unreachable.
                self.mark_as_escaped(alloc_);
                return fallback;
            }
            return val;
        }
        fallback
    }

    pub unsafe fn try_get_key_for(&self, addr: ObjectField) -> Key {
        let key_it =
            RawHashSetKey::find_mut::<ObjectField, map_slot_type<ObjectField, Key>, ()>(&self.keys_mappings, addr.p());
        if ne(key_it.p(), Ptr::to(&mut RawHashSetKey::end_mut::<map_slot_type<ObjectField, Key>>(&self.keys_mappings)))
        {
            return key_it.arrow().second;
        }
        Key::new()
    }

    pub unsafe fn try_get_candidate_inlined_allocation(
        &self,
        mut node: Ptr<ValueNode>,
        predecessor_index: i32,
    ) -> Ptr<InlinedAllocation> {
        node = self.resolve_base_value_node(node, predecessor_index);
        let alloc_ = node.try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
        if !alloc_.is_null() {
            if RawHashSetCandidateStatus::contains::<
                Ptr<InlinedAllocation>,
                map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
            >(&self.candidates, alloc_.p())
                && !matches!(
                    *raw_hash_map::<RawHashSetCandidateStatus>::at_mut::<Ptr<InlinedAllocation>>(
                        &self.candidates,
                        alloc_.p()
                    ),
                    CandidateStatus::CannotElide
                )
            {
                return alloc_;
            }
        }
        Ptr::null()
    }

    /// {value} is being stored into {base}. As a result, if {base} is not
    /// escaped, then {value} cannot be escaped either.
    pub unsafe fn record_dependent_allocation(&self, base: Ptr<InlinedAllocation>, value: Ptr<InlinedAllocation>) {
        if !(RawHashSetCandidateStatus::contains::<
            Ptr<InlinedAllocation>,
            map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
        >(&self.candidates, base.p())
            && !matches!(
                *raw_hash_map::<RawHashSetCandidateStatus>::at_mut::<Ptr<InlinedAllocation>>(
                    &self.candidates,
                    base.p()
                ),
                CandidateStatus::CannotElide
            ))
        {
            self.mark_as_escaped(value);
            return;
        }
        // DCHECK(candidates.contains(base));
        if !UnorderedMapInlinedAllocation::contains(&self.alloc_dependencies, base.p()) {
            UnorderedMapInlinedAllocation::insert_2(
                &self.alloc_dependencies,
                Ptr::to(&mut {
                    let a = self.zone.make_ptr::<InlinedAllocation>(self.zone, 0);
                    pair::with_u1(base, a)
                }),
            );
        }
        UnorderedSetInlinedAllocation::insert_copy(
            &*(*UnorderedMapInlinedAllocation::at(&self.alloc_dependencies, base.p())),
            value.p(),
        );
    }

    pub unsafe fn mark_as_escaped_if_candidate(&self, node: Ptr<ValueNode>, predecessor_index: i32) {
        let alloc_ = self.try_get_candidate_inlined_allocation(node, predecessor_index);
        if !alloc_.is_null() {
            self.mark_as_escaped(alloc_);
        }
    }

    pub unsafe fn mark_as_escaped(&self, alloc_: Ptr<InlinedAllocation>) {
        if self.has_escaped(alloc_) {
            return;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<19>(Ptr::new(rt::literal(b"Marking candidate:\0")))
                .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()))
                .shl_i8::<13>(Ptr::new(rt::literal(b" as escaping\0")));
        }
        if !(alloc_.has_been_analysed() && alloc_.has_escaped()) {
            alloc_.set_escaped();
        }
        *raw_hash_map::<RawHashSetCandidateStatus>::at_mut::<Ptr<InlinedAllocation>>(&self.candidates, alloc_.p())
            .m() = CandidateStatus::CannotElide;
        // Trigger revisits
        // DCHECK(alloc_definition_loop.contains(alloc));
        let defining_loop = *raw_hash_map::<RawHashSetBasicBlockInlinedAllocation>::at_mut::<Ptr<InlinedAllocation>>(
            &self.alloc_definition_loop,
            alloc_.p(),
        );
        let range = reversed(self.loop_stack.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while iterator::ne(begin, end) {
            let loop_ = begin.deref();
            if loop_.header == defining_loop {
                break;
            }
            loop_.m().has_escaped_candidate = true;
            begin.inc();
        }
        if UnorderedMapInlinedAllocation::contains(&self.alloc_dependencies, alloc_.p()) {
            let range_2 = *UnorderedMapInlinedAllocation::at(&self.alloc_dependencies, alloc_.p());
            let begin_2 = UnorderedSetInlinedAllocation::begin_mut(&*range_2);
            let end_2 = UnorderedSetInlinedAllocation::end_mut(&*range_2);
            while ne_hash_const_iterator(begin_2, end_2) {
                let other = *begin_2.deref();
                if RawHashSetCandidateStatus::contains::<
                    Ptr<InlinedAllocation>,
                    map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
                >(&self.candidates, other.p())
                    && !matches!(
                        *raw_hash_map::<RawHashSetCandidateStatus>::at_mut::<Ptr<InlinedAllocation>>(
                            &self.candidates,
                            other.p()
                        ),
                        CandidateStatus::CannotElide
                    )
                {
                    self.mark_as_escaped(other);
                }
                begin_2.inc();
            }
        }
    }

    pub unsafe fn has_escaped(&self, alloc_: Ptr<InlinedAllocation>) -> bool {
        matches!(
            *raw_hash_map::<RawHashSetCandidateStatus>::at_mut::<Ptr<InlinedAllocation>>(&self.candidates, alloc_.p()),
            CandidateStatus::CannotElide
        )
    }
}

pub unsafe fn update_virtual_objects(deopt_frame: Ptr<DeoptFrame>, virtual_objects: Ptr<VirtualObjectList>) {
    if matches!(deopt_frame.type_(), FrameType::InterpretedFrame) {
        deopt_frame.as_interpreted_mut().set_last_virtual_object(virtual_objects.head());
        return;
    }
    rt::dcheck!(!deopt_frame.parent_mut().is_null());
    update_virtual_objects(deopt_frame.parent_mut(), virtual_objects);
}

/// The elided objects that a deopt frame needs: those that it uses itself, and
/// those in their fields. Each is there once, in the state that it has at the
/// frame's place in the program.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectsOfFrame {
    pub data: Ptr<EscapeAnalysisData>,
    pub seen: FlatHashSetInlinedAllocation,
    pub worklist: SmallVector<Ptr<InlinedAllocation>, 8>,
    pub tracer: Tracer,
}

impl ObjectsOfFrame {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.worklist.destroy();
        self.seen.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, data: Ptr<EscapeAnalysisData>) {
        self.m().data = data;
        self.m().seen = FlatHashSetInlinedAllocation::new();
        self.worklist.construct();
        self.m().tracer = Tracer::new(data.compilation_info);
    }

    /// Returns what {value} is at the frame's place, and adds a use of it.
    #[inline]
    pub unsafe fn use_(&self, value: Ptr<ValueNode>) -> Ptr<ValueNode> {
        // Phis for loops that turned out not to be needed are Identities now.
        let resolved = self.data.resolve_base_value_node(value, -1).unwrap_identities_mut();
        // We didn't increment use-count when cloning the DeoptFrame (because the
        // VirtualObjects weren't ready yet), so we need to do it now.
        // TODO(dmercadier): we can't decrement use-count of the original DeoptFrame
        // because it could be cloned multiple times, which would lead to wrongly
        // decrementing multiple times. Figure out a way to get accurate use-counts
        // after escape analysis.
        resolved.add_use();
        let allocation = self.data.try_get_candidate_inlined_allocation(resolved, -1);
        if !allocation.is_null() {
            if raw_hash_set_2::<FlatHashSetPolicy<Ptr<InlinedAllocation>>>::insert::<
                Ptr<InlinedAllocation>,
                Ptr<InlinedAllocation>,
                (),
            >(&self.seen, allocation)
            .second
            {
                self.worklist.push_back(allocation);
            }
        }
        resolved
    }

    /// Takes a snapshot of the objects that were used. Objects can be recursive
    /// (and mutually recursive), and several can use the same one.
    #[inline]
    pub unsafe fn take_snapshot(&self) -> VirtualObjectList {
        let virtual_objects = VirtualObjectList::new();
        let mut next_id: i32 = 0;
        while !self.worklist.empty() {
            let allocation = *self.worklist.back_mut();
            self.worklist.pop_back(1);
            let existing_vobj = allocation.object();
            let mut slot_count = existing_vobj.slot_count();
            rt::object!(SmallVector<MapRef, 8>, maps = self.data.get_maps(allocation));
            // DCHECK(!maps.empty());
            let vobj = NodeBase::make_usize_with_5_args::<
                VirtualObject,
                Ptr<MapRef>,
                i32,
                Ptr<i32>,
                _,
                i32,
                _,
                _,
                _,
                ObjectLayout,
                Ptr<ValueNode>,
            >(
                self.data.zone,
                0,
                maps.index_mut(0),
                Ptr::to(&mut { next_id }),
                Ptr::to(&mut existing_vobj.object_layout()),
                slot_count.p(),
                Ptr::to(&mut self.data.zone.allocate_array::<Ptr<ValueNode>>(slot_count as usize)),
            );
            next_id = next_id.wrapping_add(1);
            self.labeller().register_node(vobj.cast());
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<14>(Ptr::new(rt::literal(b">> new Vobj: \0")))
                    .shl(self.labeller().node_id(vobj.cast()))
                    .shl_i8::<16>(Ptr::new(rt::literal(b" for candidate \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id(allocation.base.base.base.base.base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                        allocation.base.base.base.base.base.base.p(),
                        false,
                        false,
                    )));
            }
            let mut i: i32 = 0;
            while i < slot_count {
                let offset = vobj.field_for_slot(i).offset;
                let field_value = self.data.get(allocation, offset);
                // The allocation dominates the frame, so its fields have values.
                check_not_null!(field_value, c"(field_value) != nullptr");
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<12>(Ptr::new(rt::literal(b">>> offset=\0")))
                        .shl(offset)
                        .shl_i8::<8>(Ptr::new(rt::literal(b" value=\0")))
                        .shl(self.labeller().node_id(field_value.base.base.p()));
                }
                vobj.set(offset as u32, self.use_(field_value));
                i += 1;
            }
            vobj.set_allocation(allocation);
            vobj.set_belongs_to_one_frame();
            virtual_objects.add(vobj);
        }
        virtual_objects
    }

    #[inline]
    pub unsafe fn labeller(&self) -> Ptr<MaglevGraphLabeller> { self.data.labeller() }
}

impl rt::Destroy for ObjectsOfFrame {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectsOfFrame) { ObjectsOfFrame::destroy(&*this) }
}

pub unsafe fn update_interpreted_frame(frame: Ptr<InterpretedDeoptFrame>, objects: Ptr<ObjectsOfFrame>) {
    *frame.closure_mut().m() = objects.use_(*frame.closure_mut());
    frame.frame_state().for_each_value_2(frame.unit(), move |value: Ptr<Ptr<ValueNode>>, owner: Register| {
        *value.m() = objects.use_(*value);
    });
}

pub unsafe fn update_inlined_arguments_frame(frame: Ptr<InlinedArgumentsDeoptFrame>, objects: Ptr<ObjectsOfFrame>) {
    *frame.closure_mut().m() = objects.use_(*frame.closure_mut());
    let range = frame.arguments();
    for value in rt::each(range.begin(), range.end()) {
        *value.m() = objects.use_(*value);
    }
}

pub unsafe fn update_construct_invoke_stub_frame(
    frame: Ptr<ConstructInvokeStubDeoptFrame>,
    objects: Ptr<ObjectsOfFrame>,
) {
    // Note that while the receiver cannot be elided, it could still be a
    // LoadTaggedField from an elided base, in which case it still need to be
    // updated to bypass the load.
    *frame.receiver_mut().m() = objects.use_(*frame.receiver_mut());
    *frame.context_mut().m() = objects.use_(*frame.context_mut());
}

pub unsafe fn update_builtin_continuation_frame(
    frame: Ptr<BuiltinContinuationDeoptFrame>,
    objects: Ptr<ObjectsOfFrame>,
) {
    *frame.context_mut().m() = objects.use_(*frame.context_mut());
    let range = frame.parameters();
    for value in rt::each(range.begin(), range.end()) {
        *value.m() = objects.use_(*value);
    }
}

/// TODO(dmercadier): update_frame_state could probably reuse
/// DeoptInfoVisitor::VisitSingleFrame.
pub unsafe fn update_frame_state(frame_state: Ptr<DeoptFrame>, objects: Ptr<ObjectsOfFrame>) {
    if !frame_state.parent_mut().is_null() {
        update_frame_state(frame_state.parent_mut(), objects);
    }
    match frame_state.type_() {
        FrameType::InterpretedFrame => {
            update_interpreted_frame(frame_state.as_interpreted_mut(), objects);
        }
        FrameType::InlinedArgumentsFrame => {
            update_inlined_arguments_frame(frame_state.as_inlined_arguments_mut(), objects);
        }
        FrameType::ConstructInvokeStubFrame => {
            update_construct_invoke_stub_frame(frame_state.as_construct_stub_mut(), objects);
        }
        FrameType::BuiltinContinuationFrame => {
            update_builtin_continuation_frame(frame_state.as_builtin_continuation_mut(), objects);
        }
    }
}

pub unsafe fn clone_compact_interpreter_frame_state(
    input_frame_state: Ptr<CompactInterpreterFrameState>,
    info: Ptr<MaglevCompilationUnit>,
    zone: Ptr<Zone>,
) -> Ptr<CompactInterpreterFrameState> {
    let new_frame_state = zone.make(CompactInterpreterFrameState::new(info, input_frame_state.liveness()));
    new_frame_state.for_each_value_mut(info, move |entry: Ptr<Ptr<ValueNode>>, reg: Register| {
        *entry.m() = input_frame_state.get_value_of(reg, info);
    });
    new_frame_state
}

pub unsafe fn clone_interpreted_frame(
    input_frame: Ptr<InterpretedDeoptFrame>,
    parent: Ptr<DeoptFrame>,
    zone: Ptr<Zone>,
) -> Ptr<InterpretedDeoptFrame> {
    let frame_state = clone_compact_interpreter_frame_state(input_frame.frame_state(), input_frame.unit(), zone);
    zone.make_interpreted_deopt_frame(
        input_frame.unit(),
        frame_state,
        input_frame.closure(),
        input_frame.last_virtual_object(),
        input_frame.bytecode_position(),
        input_frame.source_position(),
        parent,
    )
}

pub unsafe fn clone_inlined_arguments_frame(
    input_frame: Ptr<InlinedArgumentsDeoptFrame>,
    parent: Ptr<DeoptFrame>,
    zone: Ptr<Zone>,
) -> Ptr<InlinedArgumentsDeoptFrame> {
    let p = input_frame.unit();
    let a = input_frame.bytecode_position();
    let a_2 = input_frame.closure();
    let a_3 = zone.clone_vector(input_frame.arguments());
    zone.make_inlined_arguments_deopt_frame(p, a, a_2, a_3, parent)
}

pub unsafe fn clone_construct_invoke_stub_frame(
    input_frame: Ptr<ConstructInvokeStubDeoptFrame>,
    parent: Ptr<DeoptFrame>,
    zone: Ptr<Zone>,
) -> Ptr<ConstructInvokeStubDeoptFrame> {
    zone.make_construct_invoke_stub_deopt_frame(
        input_frame.unit(),
        input_frame.source_position(),
        input_frame.receiver(),
        input_frame.context(),
        parent,
    )
}

pub unsafe fn clone_builtin_continuation_frame(
    input_frame: Ptr<BuiltinContinuationDeoptFrame>,
    parent: Ptr<DeoptFrame>,
    zone: Ptr<Zone>,
) -> Ptr<BuiltinContinuationDeoptFrame> {
    let p = input_frame.builtin_id();
    let a = zone.clone_vector(input_frame.parameters());
    let a_2 = input_frame.context();
    let a_3 = if input_frame.is_javascript() {
        OptionalJSFunctionRef::from_ref_js_function_ref(input_frame.javascript_target())
    } else {
        OptionalJSFunctionRef::new()
    };
    zone.make_builtin_continuation_deopt_frame(*p, a, a_2, a_3, parent)
}

/// TODO(dmercadier): share the frame cloning helpers with MaglevLoopPeeler
/// (which has clone_deopt_frame).
pub unsafe fn deep_clone(input_frame: Ptr<DeoptFrame>, zone: Ptr<Zone>) -> Ptr<DeoptFrame> {
    // TODO(dmercadier): we don't really need to clone all DeoptFrames: we just
    // need to clone the ones that have elided InlinedAllocation inputs.
    let mut parent: Ptr<DeoptFrame> = Ptr::null();
    if !input_frame.parent().is_null() {
        parent = deep_clone(input_frame.parent(), zone);
    }
    match input_frame.type_() {
        FrameType::InterpretedFrame => clone_interpreted_frame(input_frame.as_interpreted(), parent, zone).cast(),
        FrameType::InlinedArgumentsFrame => {
            clone_inlined_arguments_frame(input_frame.as_inlined_arguments(), parent, zone).cast()
        }
        FrameType::ConstructInvokeStubFrame => {
            clone_construct_invoke_stub_frame(input_frame.as_construct_stub(), parent, zone).cast()
        }
        FrameType::BuiltinContinuationFrame => {
            clone_builtin_continuation_frame(input_frame.as_builtin_continuation(), parent, zone).cast()
        }
    }
}

impl EscapeAnalysis {
    pub unsafe fn run(graph: Ptr<Graph>, compilation_info: Ptr<MaglevCompilationInfo>, phase_zone: Ptr<Zone>) {
        rt::object!(analyzer = Self::construct(graph, compilation_info, phase_zone));
        analyzer.analyze_candidates();
        if !analyzer.has_elidable_candidates() {
            let tracer_ = Tracer::new(compilation_info);
            if tracer_.info().flags().trace_escape_analysis && tracer_.is_enabled() {
                rt::object!(t = TraceLogger::construct(tracer_));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<40>(Ptr::new(rt::literal(b"No potential candidate found, stopping.\0")));
            }
            return;
        }
        analyzer.elide_candidates();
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
    pub data: Ptr<EscapeAnalysisData>,
    pub tracer: Tracer,
}

impl AnalyzerPrePass {
    #[inline]
    pub unsafe fn new(data: Ptr<EscapeAnalysisData>) -> Self {
        Self { data, tracer: Tracer::new(data.compilation_info) }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        if block.is_exception_handler_block() {
            self.data.m().has_exception_handler = true;
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        p1: Ptr<LoadTaggedField>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assume_map(&self, p1: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        p1: Ptr<CheckMapsWithMigrationAndDeopt>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(&self, p1: Ptr<StoreInt32>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps(&self, p1: Ptr<CheckMaps>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, p1: Ptr<StoreMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        &self,
        p1: Ptr<StoreFixedDoubleArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        &self,
        p1: Ptr<LoadFixedDoubleArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        &self,
        p1: Ptr<LoadFixedArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_float64(&self, p1: Ptr<StoreFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        p1: Ptr<StoreTaggedFieldWithWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        p1: Ptr<AssertEscapeAnalysisElided>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        p1: Ptr<StoreTaggedFieldNoWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        p1: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        p1: Ptr<CheckMapsWithMigration>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        &self,
        p1: Ptr<BranchIfReferenceEqual>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_float64(&self, p1: Ptr<LoadFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        p1: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_inlined_allocation(
        &self,
        mut node: Ptr<InlinedAllocation>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let inserted = raw_hash_map::<RawHashSetCandidateStatus>::try_emplace_2::<
            Ptr<InlinedAllocation>,
            CandidateStatus,
            RawHashSetIteratorInlinedAllocationCandidateStatus,
            Ptr<Ptr<InlinedAllocation>>,
        >(&self.data.candidates, node.p(), Ptr::to(&mut CandidateStatus::CanMaybeElide))
        .second;
        if !inserted {
            // If {node} is already recorded, it must be because it got marked as
            // CannotElide as the backedge of a loop phi (since otherwise we always
            // visit definitions before uses).
            // DCHECK_EQ(it->second, CandidateStatus::CannotElide);
            rt::dcheck!(node.has_escaped());
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        // Phis make their input escape but need a special overload in order to keep
        // the overloads in this class in sync with the CandidateAnalyzer and the
        // Elider (cf the HasSpecificProcess check).
        self.process_node_node_base(node.base.base.p(), state)
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, node: Ptr<NodeT>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // Any operation that isn't whitelisted in NOT_ESCAPING_OPS is assumed to
        // make its inputs escape.
        let range = node.cast::<NodeBase>().inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            let mut alloc_ =
                input.node().try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
            if !alloc_.is_null() {
                *self.data.candidates.index::<Ptr<InlinedAllocation>, CandidateStatus, Ptr<InlinedAllocation>, RawHashSetIteratorInlinedAllocationCandidateStatus, Ptr<Ptr<InlinedAllocation>>>(alloc_.p()).m() = CandidateStatus::CannotElide;
                if !alloc_.has_been_analysed() {
                    alloc_.set_escaped();
                    // DCHECK(alloc->has_escaped());
                }
            }
            begin.inc();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_node_base(&self, node: Ptr<NodeBase>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // Any operation that isn't whitelisted in NOT_ESCAPING_OPS is assumed to
        // make its inputs escape.
        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            let mut alloc_ =
                input.node().try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
            if !alloc_.is_null() {
                *raw_hash_map::<RawHashSetCandidateStatus>::index::<
                    Ptr<InlinedAllocation>,
                    CandidateStatus,
                    Ptr<InlinedAllocation>,
                    RawHashSetIteratorInlinedAllocationCandidateStatus,
                    Ptr<Ptr<InlinedAllocation>>,
                >(&self.data.candidates, alloc_.p())
                .m() = CandidateStatus::CannotElide;
                if !alloc_.has_been_analysed() {
                    alloc_.set_escaped();
                    // DCHECK(alloc->has_escaped());
                }
            }
            begin.inc();
        }
        ProcessResult::Continue
    }
}

rt::forward!(AnalyzerPrePass as New<EscapeAnalysisData>: new(data: Ptr<EscapeAnalysisData>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CandidateAnalyzer {
    pub data: Ptr<EscapeAnalysisData>,
    pub tracer: Tracer,
}

impl CandidateAnalyzer {
    #[inline]
    pub unsafe fn new(data: Ptr<EscapeAnalysisData>) -> Self {
        Self { data, tracer: Tracer::new(data.compilation_info) }
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<InlinedAllocation>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if node.has_been_analysed() && node.has_escaped() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<41>(Ptr::new(rt::literal(b"Not recording already-escaping candidate\0")));
            }
            return ProcessResult::Continue;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<31>(Ptr::new(rt::literal(b"Recording potential candidate \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                    node.base.base.base.base.base.base.p(),
                    false,
                    false,
                )));
        }
        // The GraphBuilder never creates ConsStrings for Turbolev since Turboshaft
        // has a StringEscapeAnalysis phase that takes care of elided non-escaping
        // NewConsString and StringConcat.
        // TODO(dmercadier): handle ConsStrings here as well; now that there is this
        // analysis there is no point in keeping StringEscapeAnalysis in Turboshaft.
        rt::dcheck!(!matches!(node.object().object_type(), ObjectType::ConsString));
        // If we're revisiting a loop, then {node} could already have an entry in
        // {candidates}, in which case its status shouldn't be kCannoElide
        // (otherwise the initial `if` in this function should have early-returned).
        // DCHECK_IMPLIES(candidates().contains(node), candidates().at(node) != CandidateStatus::CannotElide);
        // Recording as a new candidate for eliding. Note that, as mentioned above,
        // their might already be an entry for {node} in {candidates}, but we can
        // just safely override it.
        RawHashSetCandidateStatus::insert_move::<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>(
            &*self.candidates(),
            Ptr::to(&mut pair::with_u1(node, CandidateStatus::CanMaybeElide)),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        node: Ptr<AssertEscapeAnalysisElided>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0"))).shl_i8::<71>(Ptr::new(rt::literal(
                b"Process AssertEscapeAnalysisElided in CandidateAnalyzer: doing nothing\0",
            )));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        let alloc_ = self.data.try_get_candidate_inlined_allocation(node.value_input_mut().node(), -1);
        if !alloc_.is_null() {
            {
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<33>(Ptr::new(rt::literal(b"Process(StoreMap) for candidate \0")))
                        .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()))
                        .shl_i8::<15>(Ptr::new(rt::literal(b" (StoreMap id=\0")))
                        .shl(self.labeller().node_id(node.base.base.base.base.base.p()))
                        .shl_i8::<2>(Ptr::new(rt::literal(b")\0")));
                }
            }
            let map_node = self.data.graph.get_constant(node.map().base.base);
            self.process_field_store(
                node.base.base.base.base.base.p(),
                alloc_.base.base.base.base.p(),
                offset_of!(HeapObject, map) as i32,
                map_node,
            );
            return ProcessResult::Continue;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_field_store(
        &self,
        node: Ptr<NodeBase>,
        base: Ptr<ValueNode>,
        offset: i32,
        mut value: Ptr<ValueNode>,
    ) {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<25>(Ptr::new(rt::literal(b"ProcessFieldStore: base=\0")))
                .shl(self.labeller().node_id(base.base.base.p()))
                .shl_i8::<9>(Ptr::new(rt::literal(b" offset=\0")))
                .shl(offset)
                .shl_i8::<8>(Ptr::new(rt::literal(b" value=\0")))
                .shl(self.labeller().node_id(value.base.base.p()));
        }
        value = self.data.resolve_base_value_node(value, -1);
        let alloc_ = self.data.try_get_candidate_inlined_allocation(base, -1);
        if !alloc_.is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<31>(Ptr::new(rt::literal(b" > base is actually candidate:\0")))
                    .shl(self.labeller().node_id(base.base.base.p()))
                    .shl_i8::<14>(Ptr::new(rt::literal(b" => recording\0")));
            }
            let key = self.data.get_or_create_key(alloc_, offset);
            let value_alloc = self.data.try_get_candidate_inlined_allocation(value, -1);
            if !value_alloc.is_null() {
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<23>(Ptr::new(rt::literal(b" > Value is candidate:\0")))
                        .shl(self.labeller().node_id(value_alloc.base.base.base.base.base.base.p()))
                        .shl_i8::<25>(Ptr::new(rt::literal(b" => recording dependency\0")));
                }
                self.data.record_dependent_allocation(alloc_, value_alloc);
            }
            // DCHECK_NOT_NULL(key.data().base);
            rt::dcheck!(!value.is_null());
            self.field_values().set(key, value);
        } else {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0"))).shl_i8::<76>(Ptr::new(rt::literal(
                    b" > base is not candidate; checking if value needs to be marked as escaping.\0",
                )));
            }
            self.data.mark_as_escaped_if_candidate(value, -1);
        }
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.base.base.base.p(), false, false)));
        }
        self.process_field_store(
            node.base.base.base.base.base.p(),
            node.object_input().node(),
            (*node).offset(),
            node.value_input().node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.base.base.base.p(), false, false)));
        }
        self.process_field_store(
            node.base.base.base.base.base.p(),
            node.object_input().node(),
            (*node).offset(),
            node.value_input().node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_int32(&self, node: Ptr<StoreInt32>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.base.base.base.p(), false, false)));
        }
        self.process_field_store(
            node.base.base.base.base.base.p(),
            node.object_input().node(),
            (*node).offset(),
            node.value_input().node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fixed_array_store_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let index_node =
            node.index_input().node().try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>();
        if !index_node.is_null() {
            let index = index_node.value();
            // Note that in unreachable code, {index} could be negative or too large,
            // but this shouldn't be possible here, since the GraphOptimizer should
            // truncate the graph in such cases.
            check!(
                index >= 0 && index as u32 <= FixedArray::MAX_LENGTH,
                c"index >= 0 && static_cast<uint32_t>(index) <= FixedArrayT::kMaxLength"
            );
            let offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index);
            // DCHECK_NE(offset, offsetof(FixedArrayT, map));
            self.process_field_store(node.cast(), node.elements_input().node(), offset, node.value_input().node());
            return ProcessResult::Continue;
        }
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array.
        self.data.mark_as_escaped_if_candidate(node.elements_input().node(), -1);
        self.data.mark_as_escaped_if_candidate(node.value_input().node(), -1);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fixed_array_store_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let index_node =
            node.index_input().node().try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>();
        if !index_node.is_null() {
            let index = index_node.value();
            // Note that in unreachable code, {index} could be negative or too large,
            // but this shouldn't be possible here, since the GraphOptimizer should
            // truncate the graph in such cases.
            check!(
                index >= 0 && index as u32 <= FixedArray::MAX_LENGTH,
                c"index >= 0 && static_cast<uint32_t>(index) <= FixedArrayT::kMaxLength"
            );
            let offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(index);
            // DCHECK_NE(offset, offsetof(FixedArrayT, map));
            self.process_field_store(node.cast(), node.elements_input().node(), offset, node.value_input().node());
            return ProcessResult::Continue;
        }
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array.
        self.data.mark_as_escaped_if_candidate(node.elements_input().node(), -1);
        self.data.mark_as_escaped_if_candidate(node.value_input().node(), -1);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_fixed_array_store_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let index_node = node
            .index_input_mut()
            .node()
            .try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>();
        if !index_node.is_null() {
            let index = index_node.value();
            // Note that in unreachable code, {index} could be negative or too large,
            // but this shouldn't be possible here, since the GraphOptimizer should
            // truncate the graph in such cases.
            check!(
                index >= 0 && index as u32 <= MAX_LENGTH,
                c"index >= 0 && static_cast<uint32_t>(index) <= FixedArrayT::kMaxLength"
            );
            let offset = <PrimitiveArrayBase<FixedDoubleArray, f64>>::offset_of_element_at(index);
            // DCHECK_NE(offset, offsetof(FixedArrayT, map));
            self.process_field_store(
                node.cast(),
                node.elements_input_mut().node(),
                offset,
                node.value_input_mut().node(),
            );
            return ProcessResult::Continue;
        }
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array.
        self.data.mark_as_escaped_if_candidate(node.elements_input_mut().node(), -1);
        self.data.mark_as_escaped_if_candidate(node.value_input_mut().node(), -1);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_fixed_array_store_store_fixed_array_element_no_write_barrier(node)
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_fixed_array_store_store_fixed_array_element_with_write_barrier(node)
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_fixed_array_store_store_fixed_double_array_element(node)
    }

    #[inline]
    pub unsafe fn process_store_float64(&self, node: Ptr<StoreFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.base.base.base.p(), false, false)));
        }
        self.process_field_store(
            node.base.base.base.base.base.p(),
            node.object_input().node(),
            (*node).offset(),
            node.value_input().node(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn is_guaranteed_to_pass_map_check(
        &self,
        alloc_: Ptr<InlinedAllocation>,
        maps: Ptr<ZoneCompactSet<MapRef>>,
    ) -> bool {
        rt::dcheck!(alloc_ == self.data.try_get_candidate_inlined_allocation(alloc_.base.base.base.base.p(), -1));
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
        rt::object!(SmallVector<MapRef, 8>, possible_maps = self.data.get_maps(alloc_));
        for object_map in rt::values(possible_maps.begin_mut(), possible_maps.end_mut()) {
            let mut map_found = false;
            let begin = maps.begin();
            let end = maps.end();
            while begin.ne(end) {
                let allowed_map = begin.deref();
                if eq_object_ref(object_map.base.base, allowed_map.base.base) {
                    map_found = true;
                    break;
                }
                begin.inc();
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
    pub unsafe fn process_check_maps_check_maps(&self, node: Ptr<CheckMaps>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let alloc_ = self.data.try_get_candidate_inlined_allocation(node.receiver_input().node(), -1);
        if !alloc_.is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<26>(Ptr::new(rt::literal(b" > receiver is candidate:\0")))
                    .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()));
            }
            if !self.is_guaranteed_to_pass_map_check(alloc_, node.maps()) {
                // TODO(dmercadier): we could also make sure that at least one of
                // {possible_maps} is in {allowed_map}; otherwise we can just deopt (but
                // it might still be worth to elide the object, since this might be a
                // path that's never reached at runtime!). Well not quite: this is also
                // called from CheckMapsWithMigration, which shouldn't deopt when the
                // map is wrong but instead try to migrate it...
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0"))).shl_i8::<66>(Ptr::new(rt::literal(
                        b" >> object doesn't have the correct map. Removing from candidates\0",
                    )));
                }
                self.data.mark_as_escaped(alloc_);
            } else if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<55>(Ptr::new(rt::literal(b" >> object is guranteed to pass Map check; will remove\0")));
            }
            return ProcessResult::Continue;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let alloc_ = self.data.try_get_candidate_inlined_allocation(node.receiver_input().node(), -1);
        if !alloc_.is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<26>(Ptr::new(rt::literal(b" > receiver is candidate:\0")))
                    .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()));
            }
            if !self.is_guaranteed_to_pass_map_check(alloc_, node.maps()) {
                // TODO(dmercadier): we could also make sure that at least one of
                // {possible_maps} is in {allowed_map}; otherwise we can just deopt (but
                // it might still be worth to elide the object, since this might be a
                // path that's never reached at runtime!). Well not quite: this is also
                // called from CheckMapsWithMigration, which shouldn't deopt when the
                // map is wrong but instead try to migrate it...
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0"))).shl_i8::<66>(Ptr::new(rt::literal(
                        b" >> object doesn't have the correct map. Removing from candidates\0",
                    )));
                }
                self.data.mark_as_escaped(alloc_);
            } else if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<55>(Ptr::new(rt::literal(b" >> object is guranteed to pass Map check; will remove\0")));
            }
            return ProcessResult::Continue;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let alloc_ = self.data.try_get_candidate_inlined_allocation(node.receiver_input().node(), -1);
        if !alloc_.is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<26>(Ptr::new(rt::literal(b" > receiver is candidate:\0")))
                    .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()));
            }
            if !self.is_guaranteed_to_pass_map_check(alloc_, node.maps()) {
                // TODO(dmercadier): we could also make sure that at least one of
                // {possible_maps} is in {allowed_map}; otherwise we can just deopt (but
                // it might still be worth to elide the object, since this might be a
                // path that's never reached at runtime!). Well not quite: this is also
                // called from CheckMapsWithMigration, which shouldn't deopt when the
                // map is wrong but instead try to migrate it...
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0"))).shl_i8::<66>(Ptr::new(rt::literal(
                        b" >> object doesn't have the correct map. Removing from candidates\0",
                    )));
                }
                self.data.mark_as_escaped(alloc_);
            } else if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<55>(Ptr::new(rt::literal(b" >> object is guranteed to pass Map check; will remove\0")));
            }
            return ProcessResult::Continue;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_(&self, node: Ptr<CheckMaps>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.process_check_maps_check_maps(node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_migration(node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_migration_and_deopt(node)
    }

    #[inline]
    pub unsafe fn process_assume_map(&self, p1: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // Shouldn't make its input escape.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        mut node: Ptr<LoadTaggedField>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Shouldn't make its input escape.
        let mut resolved = self.data.resolve_load_base(node.value_input(), (*node).offset(), node.cast(), -1);
        raw_hash_map::<RawHashSetValueNodeLoadTaggedField>::insert_or_assign::<LoadTaggedField>(
            &self.data.loaded_values,
            node.p(),
            resolved.p(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        &self,
        node: Ptr<LoadFixedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // TODO(dmercadier): handle non-constant indices. This will require
        // stack-allocating the array. For now, we just go to the generic Process
        // overload.
        self.process_node_node_base(node.base.base.base.base.base.base.p(), state)
    }

    #[inline]
    pub unsafe fn process_load_float64(&self, node: Ptr<LoadFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.p(), false, false)));
        }
        // Not escaping input.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // Only need to escape the input if the input is non-constant.
        if !node.index_input().node().is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>() {
            // TODO(dmercadier): handle non-constant indices. This will require
            // stack-allocating the array.
            self.data.mark_as_escaped_if_candidate(node.elements_input().node(), -1);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_branch_if_reference_equal(
        &self,
        node: Ptr<BranchIfReferenceEqual>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // No need to invalidate: if either {left_input} or {right_input} can be
        // elided but not the other one, then they are not the same object. And if
        // they both can be elided, then we can check if they are the same object or
        // not.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(&self, phi: Ptr<Phi>) {
        // TODO(dmercadier): enable merging escape analysis candidates when they
        // flow into Phis.
        // When visiting a loop header for the 1st time, the backedge predecessor
        // has no snapshot yet, and thus no value to look up: its inputs are handled
        // by mark_escaping_loop_phi_backedges when reaching the JumpLoop instead.
        rt::dcheck!(self.data.merged_predecessor_count <= NodeBase::input_count(&*phi));
        let mut i: i32 = 0;
        while i < self.data.merged_predecessor_count {
            let input = phi.input_node_mut(i);
            // Note the `, i` in the call to mark_as_escaped_if_candidate: this is the
            // reason for this overload: not all Phi inputs dominate the current block
            // (they only have to dominate the corresponding predecessor), and so this
            // `i` will be used when querying the FieldValuesTable to look up values
            // in `i`th predecessor instead of in the current block.
            self.data.mark_as_escaped_if_candidate(input, i);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn process_phi_(&self, phi: Ptr<Phi>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.process_phi(phi);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, node: Ptr<NodeT>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(dmercadier): consider running proper DCE before escape analysis
        // to not block escape analysis on dead nodes.

        let range = node.cast::<NodeBase>().inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            let input_node = self.data.resolve_base(input, -1);
            self.data.mark_as_escaped_if_candidate(input_node, -1);
            begin.inc();
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(&self, node: Ptr<NodeT>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(dmercadier): consider running proper DCE before escape analysis
        // to not block escape analysis on dead nodes.

        let range = node.cast::<NodeBase>().inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            let input_node = self.data.resolve_base(input, -1);
            self.data.mark_as_escaped_if_candidate(input_node, -1);
            begin.inc();
        }
        // Because lazy frame states can generate stack trace, we must prevent
        // eliding their "receiver" and "function" fields.
        self.mark_frame_state_receiver_and_function_as_escaping(
            node.cast::<NodeBase>().lazy_deopt_info_mut().top_frame_mut(),
        );
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_node_base(&self, node: Ptr<NodeBase>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // TODO(dmercadier): consider running proper DCE before escape analysis
        // to not block escape analysis on dead nodes.

        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            let input_node = self.data.resolve_base(input, -1);
            self.data.mark_as_escaped_if_candidate(input_node, -1);
            begin.inc();
        }
        ProcessResult::Continue
    }

    /// TODO(dmercadier): could this use DeoptInfoVisitor::VisitSingleFrame?
    #[inline]
    pub unsafe fn mark_frame_state_receiver_and_function_as_escaping(&self, frame: Ptr<DeoptFrame>) {
        if !frame.parent().is_null() {
            self.mark_frame_state_receiver_and_function_as_escaping(frame.parent());
        }
        match frame.type_() {
            FrameType::InterpretedFrame => {
                let interpreted_frame = frame.as_interpreted();
                self.data.mark_as_escaped_if_candidate(interpreted_frame.closure(), -1);
                interpreted_frame.frame_state().for_each_value(
                    interpreted_frame.unit(),
                    move |node: Ptr<ValueNode>, reg: Register| {
                        // TODO(dmercadier): maglev checks function_closure here, but I
                        // don't think that's possible right? Or, if it is, it should be a
                        // duplicate with interprete_frame.closure, no?
                        rt::dcheck!(reg.ne(Register::function_closure()));
                        if reg.eq(Register::receiver()) || reg.eq(Register::function_closure()) {
                            self.data.mark_as_escaped_if_candidate(node, -1);
                        }
                    },
                );
            }
            FrameType::BuiltinContinuationFrame => {
                let continuation_frame = frame.as_builtin_continuation();
                if !continuation_frame.parameters().empty() {
                    self.data.mark_as_escaped_if_candidate(*continuation_frame.parameters().front(), -1);
                }
            }
            FrameType::InlinedArgumentsFrame | FrameType::ConstructInvokeStubFrame => {}
        }
    }

    #[inline]
    pub unsafe fn field_values(&self) -> Ptr<FieldValuesTable> { self.data.field_values.p() }

    #[inline]
    pub unsafe fn labeller(&self) -> Ptr<MaglevGraphLabeller> { self.data.labeller() }

    #[inline]
    pub unsafe fn candidates(&self) -> Ptr<Candidates> { self.data.candidates.p() }
}

rt::forward!(CandidateAnalyzer as Process<StoreMap>: process(&self, node: Ptr<StoreMap>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_map);
rt::forward!(CandidateAnalyzer as Process<StoreTaggedFieldNoWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldNoWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_no_write_barrier);
rt::forward!(CandidateAnalyzer as Process<StoreTaggedFieldWithWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldWithWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_with_write_barrier);
rt::forward!(CandidateAnalyzer as Process<StoreInt32>: process(&self, node: Ptr<StoreInt32>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32);
rt::forward!(CandidateAnalyzer as Process<StoreFixedArrayElementNoWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementNoWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_no_write_barrier);
rt::forward!(CandidateAnalyzer as Process<StoreFixedArrayElementWithWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementWithWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_with_write_barrier);
rt::forward!(CandidateAnalyzer as Process<StoreFixedDoubleArrayElement>: process(&self, node: Ptr<StoreFixedDoubleArrayElement>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_element);
rt::forward!(CandidateAnalyzer as Process<StoreFloat64>: process(&self, node: Ptr<StoreFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64);
rt::forward!(CandidateAnalyzer as Process<CheckMaps>: process(&self, node: Ptr<CheckMaps>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_);
rt::forward!(CandidateAnalyzer as Process<CheckMapsWithMigration>: process(&self, node: Ptr<CheckMapsWithMigration>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_migration);
rt::forward!(CandidateAnalyzer as Process<CheckMapsWithMigrationAndDeopt>: process(&self, node: Ptr<CheckMapsWithMigrationAndDeopt>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_migration_and_deopt);
rt::forward!(CandidateAnalyzer as Process<AssumeMap>: process(&self, p1: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_map);
rt::forward!(CandidateAnalyzer as Process<LoadTaggedField>: process(&self, node: Ptr<LoadTaggedField>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field);
rt::forward!(CandidateAnalyzer as Process<LoadFixedArrayElement>: process(&self, node: Ptr<LoadFixedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_array_element);
rt::forward!(CandidateAnalyzer as Process<LoadFloat64>: process(&self, node: Ptr<LoadFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_float64);
rt::forward!(CandidateAnalyzer as Process<LoadFixedDoubleArrayElement>: process(&self, node: Ptr<LoadFixedDoubleArrayElement>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_double_array_element);
rt::forward!(CandidateAnalyzer as Process<BranchIfReferenceEqual>: process(&self, node: Ptr<BranchIfReferenceEqual>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_reference_equal);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesTracker {
    pub base: CandidateAnalyzer,
    pub data: Ptr<EscapeAnalysisData>,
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
    pub old_phis: ZoneVector<pair<Ptr<Phi>, Key>>,
    pub tracer: Tracer,
}

rt::derives!(FieldValuesTracker, base: CandidateAnalyzer);

impl FieldValuesTracker {
    #[inline]
    pub unsafe fn destroy(&self) { self.block_snapshots.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, data: Ptr<EscapeAnalysisData>) {
        *self.p().cast::<CandidateAnalyzer>().m() = CandidateAnalyzer::new(data);
        self.m().data = data;
        self.block_snapshots.construct(data.zone, 0);
        self.m().old_phis = ZoneVector::<pair<Ptr<Phi>, Key>>::new(data.zone);
        self.m().tracer = Tracer::new(data.compilation_info);
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<22>(Ptr::new(rt::literal(b"PreProcessBasicBlock \0")))
                .shl(block.id());
        }
        if block.is_loop() {
            self.data
                .loop_stack
                .push_back(Ptr::to(&mut EscapeAnalysisDataLoopHeader { header: block, has_escaped_candidate: false }));
        }
        self.old_phis.clear();
        let new_phis_it =
            RawHashSetPhiPair::find_mut::<Ptr<BasicBlock>, MapSlotTypePhi, ()>(&*self.new_phis(), block.p());
        if ne(new_phis_it.p(), Ptr::to(&mut RawHashSetPhiPair::end_mut::<MapSlotTypePhi>(&*self.new_phis()))) {
            // We are revisiting this block because of a loop.
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<29>(Ptr::new(rt::literal(b"> clearing previous new Phis\0")));
            }
            if block.is_loop() {
                self.old_phis.swap(new_phis_it.arrow().second);
            } else {
                new_phis_it.arrow().second.clear();
            }
        }
        // The PrePass should make escape analysis bail on exception handlers.
        rt::dcheck!(!block.is_exception_handler_block());
        self.create_snapshot_for(block);
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn create_snapshot_for(&self, block: Ptr<BasicBlock>) -> bool {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<21>(Ptr::new(rt::literal(b"> CreateSnapshotFor \0")))
                .shl(block.id());
        }
        // DCHECK(field_values().is_sealed());
        rt::object!(
            SmallVector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>, 4>,
            predecessors_snapshots = <SmallVector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>, 4>>::construct()
        );
        block.for_each_predecessor(move |mut pred: Ptr<BasicBlock>| {
            let pred_snapshot = *raw_hash_map::<RawHashSetMaybeSnapshot>::index::<
                Ptr<BasicBlock>,
                MaybeSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<BasicBlock>,
                RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot,
                Ptr<Ptr<BasicBlock>>,
            >(&self.block_snapshots, pred.p());
            if pred_snapshot.has_value() {
                predecessors_snapshots.push_back(pred_snapshot.value());
            } else {
                // If we are visiting a loop header for the 1st time, then the backedge
                // predecessor won't have a value yet.
                rt::dcheck!(block.is_loop() && pred == block.predecessor_at(block.predecessor_count().wrapping_sub(1)));
            }
        });
        let predecessor_count = predecessors_snapshots.size() as i32;
        self.data.m().merged_predecessor_count = predecessor_count;
        let mut state = optional_2::<Ptr<MergePointInterpreterFrameState>>::new();
        rt::dcheck!(!(predecessor_count > 1) || block.has_state());
        if block.has_state() {
            state = optional_2::from_value(block.state());
        }
        let mut need_revisit = false;
        let merge_field_values = {
            let need_revisit = need_revisit.p();
            let state = state.p();
            move |key: Key, predecessors: Vector<Ptr<ValueNode>>| -> Ptr<ValueNode> {
                // DCHECK_NOT_NULL(key.data().base);
                if self.data.has_escaped(key.data().base) {
                    // No need to bother introducing phis since this allocation has escaped.
                    return Ptr::null();
                }
                let mut all_predecessors_equal = true;
                for pred in rt::values(predecessors.begin(), predecessors.end()) {
                    if pred.is_null() {
                        if block.is_loop() && !(*predecessors.index(0)).is_null() {
                            // The allocation had a value for this field when entering the loop,
                            // but doesn't have one on the backedge (which can happen when a
                            // generator resume jumps into the middle of the loop, bypassing
                            // the allocation).
                            rt::dcheck!(block.state().is_resumable_loop());
                            self.data.mark_as_escaped(key.data().base);
                            *need_revisit.m() = true;
                        }
                        // This means that the allocation is not available on all predecessor
                        // paths. This is not an issue: either it will flow into a phi, in
                        // which case it will be invalidated, or it doesn't, in which case
                        // it's not "available" anymore and thus doesn't escape some subgraph
                        // (like a loop body for instance).
                        return Ptr::null();
                    }
                    if pred != *predecessors.index(0) {
                        all_predecessors_equal = false;
                    }
                }
                if all_predecessors_equal {
                    // All of the predecessors have the same value recorded for {key}, so
                    // there is no need to insert a Phi.
                    for at_2 in rt::each(self.old_phis.begin_mut(), self.old_phis.end_mut()) {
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
                            phi.overwrite_with_identity_to(*predecessors.index(0));
                            break;
                        }
                    }
                    return *predecessors.index(0);
                }
                // Check representation mismatch
                // DCHECK_GT(predecessors.size(), 0);
                let first_pred_repr = (*predecessors.index(0)).value_representation();
                let mut representation_mismatch = false;
                for i in 1..predecessor_count {
                    if first_pred_repr != (*predecessors.index(i as usize)).value_representation() {
                        representation_mismatch = true;
                        break;
                    }
                }
                if representation_mismatch {
                    // This can happen due to type confusion on dead branches where we
                    // perform type-unsafe stores (e.g. storing a Float64 to a field that
                    // is tracked as Tagged on another path).
                    if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                        rt::object!(t = TraceLogger::construct(self.tracer));
                        t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                            .shl_i8::<33>(Ptr::new(rt::literal(b"Representation mismatch for key \0")))
                            .shl(key.data().offset)
                            .shl_i8::<5>(Ptr::new(rt::literal(b" of \0")))
                            .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                            .shl(self.labeller().node_id(key.data().base.base.base.base.base.base.base.p()))
                            .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                            .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                                key.data().base.base.base.base.base.base.base.p(),
                                false,
                                false,
                            )))
                            .shl_i8::<18>(Ptr::new(rt::literal(b" -> escaping base\0")));
                    }
                    self.data.mark_as_escaped(key.data().base);
                    *need_revisit.m() = true;
                    return Ptr::null();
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
                for at_3 in rt::each(self.old_phis.begin_mut(), self.old_phis.end_mut()) {
                    let pair { first: phi, second: other_key } = *at_3;
                    if !other_key.eq(key) {
                        continue;
                    }
                    // DCHECK_EQ(phi->input_count(), predecessors.size());
                    let mut any_input_changed = false;
                    let mut i: i32 = 0;
                    while i < phi.input_count() {
                        if phi.input_node_mut(i) != *predecessors.index(i as usize) {
                            // DCHECK(!is_loop_fixpoint_check);
                            phi.change_input(i, *predecessors.index(i as usize));
                            any_input_changed = true;
                        }
                        i += 1;
                    }
                    // DCHECK_IMPLIES(is_loop_fixpoint_check, !any_input_changed);
                    self.register_new_phi(phi, block, key);
                    if any_input_changed {
                        self.process_phi(phi);
                    }
                    return phi.cast();
                }
                // DCHECK(state.has_value());
                // The "owner" field of Phis is just used for exception phis late in the
                // Maglev backend (register allocator / code generator), which new Phis
                // inserted here will never be used for (since this phase is only used for
                // Turbolev). As such, we can use anything for the owner, and thus use
                // `Register::invalid_value`.
                let fake_owner = Register { index: i32::MAX };
                // A loop header has a single forward edge, so its first visit merges a
                // single predecessor and returns above without reaching this point. By
                // the time a loop phi is created here, the backedge has been visited too.
                rt::dcheck!(!block.is_loop() || predecessor_count == block.predecessor_count());
                // TODO(dmercadier): instead of creating a proper Phi (which are 64 bytes
                // long + inputs!), we could have a custom "PseudoPhi" (name tbd)
                // structure that contains the bare minimum and would basically just be a
                // vector of Union(ValueNodes, PseudoPhi)., and only create real Phis in
                // the elider once we're sure that we're going to need them.
                let phi = NodeBase::make_usize_with_2_args::<
                    Phi,
                    Ptr<Ptr<MergePointInterpreterFrameState>>,
                    Ptr<Register>,
                    _,
                    _,
                    0,
                    0,
                >(self.zone(), predecessor_count as usize, state.value_mut(), fake_owner.p());
                // TODO(dmercadier): should we register Phis only once we're sure that
                // we'll add them to the graph? (which happens in
                // EliderBase::PostProcessBasicBlock)
                self.labeller().register_node(phi.base.base.p());
                for i in 0..predecessor_count {
                    phi.set_input(i, *predecessors.index(i as usize));
                }
                phi.change_representation((*predecessors.index(0)).value_representation());
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<21>(Ptr::new(rt::literal(b">> Created new phi: \0")))
                        .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                        .shl(self.labeller().node_id(phi.base.base.p()))
                        .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                        .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(phi.base.base.p(), false, false)));
                }
                *need_revisit.m() = true;
                self.register_new_phi(phi, block, key);
                // We need to call `process_phi` because an input of this phi could be an
                // eliding candidate, in which case we need to invalidate it.
                self.process_phi(phi);
                phi.cast()
            }
        };
        self.field_values().start_new_snapshot_closure_no_change_callback(
            vector_of::<
                _,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                SmallVector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>, 4>,
            >(predecessors_snapshots)
            .to_vector(),
            merge_field_values,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        need_revisit
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, mut block: Ptr<BasicBlock>) -> BlockProcessResult {
        // DCHECK(!field_values().is_sealed());
        let snapshot = self.field_values().seal();
        *raw_hash_map::<RawHashSetMaybeSnapshot>::index::<
            Ptr<BasicBlock>,
            MaybeSnapshot<Ptr<ValueNode>, ObjectField>,
            Ptr<BasicBlock>,
            RawHashSetIteratorBasicBlockFlatHashMapPolicyMaybeSnapshot,
            Ptr<Ptr<BasicBlock>>,
        >(&self.block_snapshots, block.p())
        .m() = MaybeSnapshot::with_snapshot(snapshot);
        let jump_loop = block.control_node().try_cast_mut::<JumpLoop, { NodeBase::OPCODE_OF_JUMP_LOOP as u16 }>();
        if !jump_loop.is_null() {
            let loop_header = jump_loop.target();
            // Any candidate flowing into a backedge need to be invalidated. When this
            // happens, mark_as_escaped will be called, which might set
            // has_escaped_candidate for the current loop, which could trigger a
            // revisit of the current loop. This means that it's important to run
            // mark_escaping_loop_phi_backedges before popping the current loop from
            // `data.loop_stack`.
            self.mark_escaping_loop_phi_backedges(loop_header);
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
            self.patch_loop_phis_backedges(loop_header, snapshot);
            // DCHECK_GT(data.loop_stack.size(), 1);
            // DCHECK_EQ(data.loop_stack.back().header, loop_header);
            let has_escaped_candidate = self.data.loop_stack.back_mut().has_escaped_candidate;
            self.data.loop_stack.pop_back();
            let prev_header_phis =
                RawHashSetPhiPair::find_mut::<Ptr<BasicBlock>, MapSlotTypePhi, ()>(&*self.new_phis(), loop_header.p());
            if ne(prev_header_phis.p(), Ptr::to(&mut RawHashSetPhiPair::end_mut::<MapSlotTypePhi>(&*self.new_phis()))) {
                self.old_phis.assign_move(prev_header_phis.arrow().second);
                prev_header_phis.arrow().second.clear();
            }
            // TODO(dmercadier): we could try to reuse the snapshot created by
            // create_snapshot_for when revisiting the loop, instead of discarding it
            // and recomputing it afterwards.
            let needs_revisit = has_escaped_candidate || self.create_snapshot_for(loop_header);
            if needs_revisit {
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<20>(Ptr::new(rt::literal(b"> Will revisit loop\0")));
                }
                // Discarding temporary snapshot.
                if !self.field_values().is_sealed() {
                    self.field_values().seal();
                }
                // TODO(dmercadier): instead of revisiting loops one by one, we could
                // instead re-run the whole processor (similar to what the
                // `RangeProcessor` does).
                return BlockProcessResult::RevisitLoop;
            } else {
                // Discarding temporary snapshot.
                if !self.field_values().is_sealed() {
                    self.field_values().seal();
                }
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn patch_loop_phis_backedges(
        &self,
        header: Ptr<BasicBlock>,
        backedge_snapshot: SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
    ) {
        if !RawHashSetPhiPair::contains::<Ptr<BasicBlock>, MapSlotTypePhi>(&*self.new_phis(), header.p()) {
            return;
        }
        // TODO(dmercadier): introduce a notion of "temporary read-only snapshot" in
        // the SnapshotTable, and start such a temporary read-only snapshot here.
        // This would be similar to the TemporaryVariableSnapshots that the
        // VariableReducer creates in Turboshaft.
        self.field_values().start_new_snapshot_initializer_list(
            initializer_list::of(&[backedge_snapshot]),
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
        let range = *raw_hash_map::<RawHashSetPhiPair>::at_mut::<Ptr<BasicBlock>>(&*self.new_phis(), header.p());
        for at_1 in rt::each(range.begin_mut(), range.end_mut()) {
            let parts = at_1;
            let phi = parts.first.p();
            let key = parts.second.p();
            let alloc_ = key.data().base;
            if self.data.has_escaped(alloc_) {
                // If {alloc} was marked as escaping while visiting the loop, there is
                // no need to patch its backedge, in particular since calling
                // `fields_values().Get(key)` could produce a garbage value.
                continue;
            }
            let backedge_val = self.data.get_field_value(*key);
            let backedge_alloc = self.data.try_get_candidate_inlined_allocation(backedge_val, -1);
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
                self.data.mark_as_escaped(backedge_alloc);
            }
            rt::dcheck!(!backedge_val.is_null());
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<32>(Ptr::new(rt::literal(b">> Updating loop phi backedge: \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id((*phi).base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new((*phi).base.base.p(), false, false)))
                    .shl_i8::<11>(Ptr::new(rt::literal(b" backedge \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id((*phi).backedge().base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                        (*phi).backedge().base.base.p(),
                        false,
                        false,
                    )))
                    .shl_i8::<5>(Ptr::new(rt::literal(b" -> \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id(backedge_val.base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(backedge_val.base.base.p(), false, false)));
            }
            (*phi).change_input((*phi).backedge_index(), backedge_val);
        }
        self.field_values().seal();
    }

    /// Invalidates any candidate that flows into a loop phi. This might trigger a
    /// loop revisit via has_escaped_candidate if the allocation was defined
    /// outside the current loop.
    /// TODO(dmercadier): try to merge objects in that case, instead of
    /// marking them as escaping.
    #[inline]
    pub unsafe fn mark_escaping_loop_phi_backedges(&self, loop_header: Ptr<BasicBlock>) {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<29>(Ptr::new(rt::literal(b"MarkEscapingLoopPhiBackedges\0")));
        }
        if !loop_header.has_phi() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<10>(Ptr::new(rt::literal(b"> no phis\0")));
            }
            return;
        }
        let range = loop_header.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            let alloc_ = self.data.try_get_candidate_inlined_allocation(phi.backedge(), -1);
            if !alloc_.is_null() {
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<11>(Ptr::new(rt::literal(b"> Marking \0")))
                        .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()))
                        .shl_i8::<13>(Ptr::new(rt::literal(b" as escaping\0")));
                }
                self.data.mark_as_escaped(alloc_);
            }
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn process(&self, mut node: Ptr<InlinedAllocation>, state: Ptr<ProcessingState>) -> ProcessResult {
        let current_loop = self.data.loop_stack.back_mut().header;
        *raw_hash_map::<RawHashSetBasicBlockInlinedAllocation>::index::<
            Ptr<InlinedAllocation>,
            Ptr<BasicBlock>,
            Ptr<InlinedAllocation>,
            RawHashSetIteratorInlinedAllocationBasicBlock,
            Ptr<Ptr<InlinedAllocation>>,
        >(&self.data.alloc_definition_loop, node.p())
        .m() = current_loop;
        CandidateAnalyzer::process(self, node, state)
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        node: Ptr<AssertEscapeAnalysisElided>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        CandidateAnalyzer::process_assert_escape_analysis_elided(self, node, state)
    }

    /// Phis don't go through the generic NodeT overload below because we don't
    /// want to create new snapshots for each Phi, because this will prevent using
    /// GetPredecessorAt, which we need in order to update Phi inputs that depend
    /// on elided values in predecessors.
    #[inline]
    pub unsafe fn process_phi_(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        CandidateAnalyzer::process_phi_(self, node, state)
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, mut node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        RawHashSetSnapshotTableSnapshot: FindOrPrepareInsertSmall<
                Ptr<NodeT>,
                map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            >,
        HashEqHash<Ptr<NodeBase>>: HashWithSeed_2<NodeT, Ptr<NodeT>>,
        HashEqEq<Ptr<NodeBase>>: CallWithValue<NodeBase, NodeT, Ptr<NodeT>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeT>, true, 0>,
                HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeT>, true, 0>,
            >,
        pair<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>: crate::src::base::iterator::New<
                Ptr<NodeT>,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<Ptr<NodeT>>,
                Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            > + crate::src::base::iterator::New<
                Ptr<NodeT>,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<Ptr<NodeT>>,
                Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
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
        if !self.field_values().is_sealed() {
            // DCHECK(!field_values().is_sealed());
            let mut snapshot = self.field_values().seal();
            self.snapshots().insert_or_assign::<NodeT>(node.p(), snapshot.p());
            self.field_values()
                .start_new_snapshot_snapshot_table_snapshot(snapshot, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        }
        CandidateAnalyzer::process_node::<NodeT>(self, node, state)
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(&self, mut node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        RawHashSetSnapshotTableSnapshot: FindOrPrepareInsertSmall<
                Ptr<NodeT>,
                map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            >,
        HashEqHash<Ptr<NodeBase>>: HashWithSeed_2<NodeT, Ptr<NodeT>>,
        HashEqEq<Ptr<NodeBase>>: CallWithValue<NodeBase, NodeT, Ptr<NodeT>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeT>, true, 0>,
                HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeT>, true, 0>,
            >,
        pair<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>: crate::src::base::iterator::New<
                Ptr<NodeT>,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<Ptr<NodeT>>,
                Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            > + crate::src::base::iterator::New<
                Ptr<NodeT>,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<Ptr<NodeT>>,
                Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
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
        if !self.field_values().is_sealed() {
            // DCHECK(!field_values().is_sealed());
            let mut snapshot = self.field_values().seal();
            self.snapshots().insert_or_assign::<NodeT>(node.p(), snapshot.p());
            self.field_values()
                .start_new_snapshot_snapshot_table_snapshot(snapshot, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        }
        <CandidateAnalyzer as Process<NodeT>>::process(self, node, state)
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy>(&self, mut node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        RawHashSetSnapshotTableSnapshot: FindOrPrepareInsertSmall<
                Ptr<NodeT>,
                map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            >,
        HashEqHash<Ptr<NodeBase>>: HashWithSeed_2<NodeT, Ptr<NodeT>>,
        HashEqEq<Ptr<NodeBase>>: CallWithValue<NodeBase, NodeT, Ptr<NodeT>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeT>, true, 0>,
                HashKey<HashEqHash<Ptr<NodeBase>>, Ptr<NodeT>, true, 0>,
            >,
        pair<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>: crate::src::base::iterator::New<
                Ptr<NodeT>,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<Ptr<NodeT>>,
                Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
            > + crate::src::base::iterator::New<
                Ptr<NodeT>,
                SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>,
                Ptr<Ptr<NodeT>>,
                Ptr<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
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
        if !self.field_values().is_sealed() {
            // DCHECK(!field_values().is_sealed());
            let mut snapshot = self.field_values().seal();
            self.snapshots().insert_or_assign::<NodeT>(node.p(), snapshot.p());
            self.field_values()
                .start_new_snapshot_snapshot_table_snapshot(snapshot, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        }
        CandidateAnalyzer::process_node_2::<NodeT>(self, node, state)
    }

    #[inline]
    pub unsafe fn register_new_phi(&self, phi: Ptr<Phi>, mut block: Ptr<BasicBlock>, key: Key) {
        let pair { first: it, second: inserted } = raw_hash_map::<RawHashSetPhiPair>::try_emplace_ptrrtcvoid(
            &*self.new_phis(),
            block.p(),
            Ptr::to(&mut Ptr::null()),
        );
        if inserted {
            it.arrow().m().second = self.zone().make(ZoneVector::<pair<Ptr<Phi>, Key>>::new(self.zone()));
        }
        it.arrow().second.push_back(Ptr::to(&mut pair::with_u1(phi, key)));
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.data.zone }

    #[inline]
    pub unsafe fn field_values(&self) -> Ptr<FieldValuesTable> { self.data.field_values.p() }

    #[inline]
    pub unsafe fn snapshots(&self) -> Ptr<ZoneAbslFlatHashMapSnapshotTableSnapshot> { self.data.snapshots.p() }

    #[inline]
    pub unsafe fn new_phis(&self) -> Ptr<ZoneAbslFlatHashMapPhiPair> { self.data.new_phis.p() }

    #[inline]
    pub unsafe fn labeller(&self) -> Ptr<MaglevGraphLabeller> { self.data.labeller() }
}

pub trait Process<T>: Sized {
    unsafe fn process(&self, node: Ptr<T>, p2: Ptr<ProcessingState>) -> ProcessResult;
}

impl EscapeAnalysis {
    /// Iterate the graph forward, tracking every field of each candidate to
    /// determine if they can be elided or not.
    pub unsafe fn analyze_candidates(&self) {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<34>(Ptr::new(rt::literal(b"EscapeAnalysis::AnalyzeCandidates\0")));
        }
        // Running a very quick pre-pass over the graph to spot candidates that
        // definitely escape and that thus don't need to be tracked. This makes the
        // main analysis faster and in some cases we can even just not run the main
        // analysis at all because the pre-pass will figure out that all candidates
        // actually escape.
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<23>(Ptr::new(rt::literal(b"Running the prepass...\0")));
        }
        // TODO(dmercadier): we should run the PrePass with the last processor before
        // Escape Analysis to save time. To do so, it would be nice if the PrePass
        // didn't need the EscapeAnalysisData. We can achieve this by not relying on
        // `data.candidates` but instead use the has_escaped bit of InlinedAllocation.
        let prepass = GraphProcessor::<AnalyzerPrePass>::new(self.data.p());
        prepass.process_graph(self.data.graph);
        if !self.has_elidable_candidates() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<51>(Ptr::new(rt::literal(b"> No candidates after the pre-pass; stopping here.\0")));
            }
            return;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<29>(Ptr::new(rt::literal(b"Running the main analysis...\0")));
        }
        rt::object!(main_analysis = GraphProcessor::<FieldValuesTracker>::construct(self.data.p()));
        main_analysis.process_graph(self.data.graph);
        // Sanity check: {loop_stack} should be empty (except for its dummy initial
        // input), since for each loop we should have pushed once at the beginning and
        // popped once at the end.
        // DCHECK_EQ(data.loop_stack.size(), 1);
        // DCHECK_EQ(data.loop_stack.back().header, nullptr);
    }

    /// Returns true if any elidable candidate is recorded in {data}.
    pub unsafe fn has_elidable_candidates(&self) -> bool {
        if self.data.has_exception_handler {
            return false;
        }
        let begin = RawHashSetCandidateStatus::begin::<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>(
            &self.data.candidates,
        );
        let end = RawHashSetCandidateStatus::end::<map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>>(
            &self.data.candidates,
        );
        while ne_const_iterator(begin.p(), end.p()) {
            let candidate = *begin.deref();
            if !matches!(candidate.second, CandidateStatus::CannotElide) {
                return true;
            }
            begin.inc();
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
    pub data: Ptr<EscapeAnalysisData>,
    pub tracer: Tracer,
}

impl DeoptFrameUpdater {
    #[inline]
    pub unsafe fn new(data: Ptr<EscapeAnalysisData>) -> Self {
        Self { data, tracer: Tracer::new(data.compilation_info) }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        // DCHECK_IMPLIES(node->properties().has_eager_deopt_info(), NodeT::kProperties.has_eager_deopt_info());
        // DCHECK_IMPLIES(node->properties().can_lazy_deopt(), NodeT::kProperties.can_lazy_deopt());
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        // DCHECK_IMPLIES(node->properties().has_eager_deopt_info(), NodeT::kProperties.has_eager_deopt_info());
        // DCHECK_IMPLIES(node->properties().can_lazy_deopt(), NodeT::kProperties.can_lazy_deopt());
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<28>(Ptr::new(rt::literal(b"> Will UpdateEagerDeoptInfo\0")));
        }
        self.update_eager_deopt_info(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        // DCHECK_IMPLIES(node->properties().has_eager_deopt_info(), NodeT::kProperties.has_eager_deopt_info());
        // DCHECK_IMPLIES(node->properties().can_lazy_deopt(), NodeT::kProperties.can_lazy_deopt());
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<28>(Ptr::new(rt::literal(b"> Will UpdateEagerDeoptInfo\0")));
        }
        self.update_eager_deopt_info(node);
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<27>(Ptr::new(rt::literal(b"> Will UpdateLazyDeoptInfo\0")));
        }
        self.update_lazy_deopt_info(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        // DCHECK_IMPLIES(node->properties().has_eager_deopt_info(), NodeT::kProperties.has_eager_deopt_info());
        // DCHECK_IMPLIES(node->properties().can_lazy_deopt(), NodeT::kProperties.can_lazy_deopt());
        // Updating deopt state.
        // TODO(dmercadier): we currently clone all DeoptInfo without even checking
        // if they have elided object inputs that would warrant cloning them. We
        // should instead first inspect the DeoptInfo to see if it has any input
        // that needs to be updated, and only then clone it.
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<27>(Ptr::new(rt::literal(b"> Will UpdateLazyDeoptInfo\0")));
        }
        self.update_lazy_deopt_info(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_eager_deopt_info<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        let new_frame_state = deep_clone(node.cast::<NodeBase>().eager_deopt_info_mut().top_frame_mut(), self.zone());
        node.cast::<NodeBase>().set_eager_deopt_info(
            self.zone(),
            new_frame_state,
            *node.cast::<NodeBase>().eager_deopt_info_mut().feedback_to_update(),
        );
        self.update_deopt_frame(new_frame_state);
        self.data.graph.add_eager_top_frame(new_frame_state);
    }

    #[inline]
    pub unsafe fn update_lazy_deopt_info<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        let new_frame_state = deep_clone(node.cast::<NodeBase>().lazy_deopt_info_mut().top_frame_mut(), self.zone());
        node.cast::<NodeBase>().set_lazy_deopt_info(
            self.zone(),
            new_frame_state,
            node.cast::<NodeBase>().lazy_deopt_info_mut().result_location(),
            node.cast::<NodeBase>().lazy_deopt_info_mut().result_size(),
            *node.cast::<NodeBase>().lazy_deopt_info_mut().feedback_to_update(),
        );
        self.update_deopt_frame(new_frame_state);
        self.data.graph.add_lazy_top_frame(
            new_frame_state,
            node.cast::<NodeBase>().lazy_deopt_info_mut().result_location(),
            node.cast::<NodeBase>().lazy_deopt_info_mut().result_size(),
        );
    }

    #[inline]
    pub unsafe fn update_deopt_frame(&self, frame: Ptr<DeoptFrame>) {
        // TODO(dmercadier): Optimize shared DeoptFrame cloning.
        // Currently, if a DeoptFrame is shared by multiple nodes in the graph,
        // we clone it for every reference. We could instead reuse a previously
        // cloned frame if the state (field values) of the virtual objects inside
        // it has not changed since it was cloned.
        // This is non-trivial because it requires tracking a "version" or "epoch"
        // for virtual object states to detect if any updates occurred between uses.
        rt::object!(objects = ObjectsOfFrame::construct(self.data));
        update_frame_state(frame, objects);
        let mut virtual_objects = objects.take_snapshot();
        update_virtual_objects(frame, virtual_objects.p());
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.data.zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Elider {
    pub data: Ptr<EscapeAnalysisData>,
    pub tracer: Tracer,
}

impl Elider {
    #[inline]
    pub unsafe fn new(data: Ptr<EscapeAnalysisData>) -> Self {
        Self { data, tracer: Tracer::new(data.compilation_info) }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        // New phis are only inserted after {block} has been processed so that they
        // aren't visited.

        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<23>(Ptr::new(rt::literal(b"PostProcessBasicBlock \0")))
                .shl(block.id());
        }
        if RawHashSetPhiPair::contains::<Ptr<BasicBlock>, MapSlotTypePhi>(&self.data.new_phis, block.p()) {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<21>(Ptr::new(rt::literal(b"> Inserting new phis\0")));
            }
            rt::dcheck!(block.has_state());
            let range = *raw_hash_map::<RawHashSetPhiPair>::at_mut::<Ptr<BasicBlock>>(&self.data.new_phis, block.p());
            for at_1 in rt::each(range.begin_mut(), range.end_mut()) {
                let parts = at_1;
                let phi = parts.first.p();
                block.add_phi(*phi);
            }
        }
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(&self, node: Ptr<InlinedAllocation>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if RawHashSetCandidateStatus::contains::<
            Ptr<InlinedAllocation>,
            map_slot_type<Ptr<InlinedAllocation>, CandidateStatus>,
        >(&*self.candidates(), node.p())
            && !matches!(
                *raw_hash_map::<RawHashSetCandidateStatus>::at_mut::<Ptr<InlinedAllocation>>(
                    &*self.candidates(),
                    node.p()
                ),
                CandidateStatus::CannotElide
            )
        {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<9>(Ptr::new(rt::literal(b"Eliding \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id(node.base.base.base.base.base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                        node.base.base.base.base.base.base.p(),
                        false,
                        false,
                    )));
            }
            node.set_elided();
            return ProcessResult::Remove;
        } else if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<13>(Ptr::new(rt::literal(b"NOT eliding \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                    node.base.base.base.base.base.base.p(),
                    false,
                    false,
                )));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn remove_if_elided_base(&self, base: Ptr<ValueNode>, node: Ptr<Node>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        if !self.data.try_get_candidate_inlined_allocation(base, -1).is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<40>(Ptr::new(rt::literal(b"> Removing because base has been elided\0")));
            }
            return ProcessResult::Remove;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<10>(Ptr::new(rt::literal(b"> Keeping\0")));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_store_map(&self, node: Ptr<StoreMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.remove_if_elided_base(node.value_input_mut().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_no_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldNoWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.remove_if_elided_base(node.object_input().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_tagged_field_with_write_barrier(
        &self,
        node: Ptr<StoreTaggedFieldWithWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.remove_if_elided_base(node.object_input().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_no_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementNoWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.remove_if_elided_base(node.elements_input().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_fixed_array_element_with_write_barrier(
        &self,
        node: Ptr<StoreFixedArrayElementWithWriteBarrier>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.remove_if_elided_base(node.elements_input().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_fixed_double_array_element(
        &self,
        node: Ptr<StoreFixedDoubleArrayElement>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.remove_if_elided_base(node.elements_input_mut().node(), node.base.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_int32(&self, node: Ptr<StoreInt32>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.remove_if_elided_base(node.object_input().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_store_float64(&self, node: Ptr<StoreFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.remove_if_elided_base(node.object_input().node(), node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_assert_escape_analysis_elided(
        &self,
        node: Ptr<AssertEscapeAnalysisElided>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<47>(Ptr::new(rt::literal(b"Process AssertEscapeAnalysisElided in Elider: \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.base.base.base.base.base.p()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.base.base.base.base.base.p(), false, false)));
        }
        let input = NodeBase::input_mut(&*node, 0).node();
        if !self.data.try_get_candidate_inlined_allocation(input, -1).is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<41>(Ptr::new(rt::literal(b"> Removing because input has been elided\0")));
            }
            return ProcessResult::Remove;
        }
        fatal!(c"Escape analysis assertion failed: %%AssertEscapeAnalysisElided input escaped or was not elided!")
    }

    #[inline]
    pub unsafe fn process_check_maps_check_maps(&self, node: Ptr<CheckMaps>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        if !self.data.try_get_candidate_inlined_allocation(node.receiver_input().node(), -1).is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<54>(Ptr::new(rt::literal(b"> vobj must have the right map, so removing CheckMaps\0")));
            }
            return ProcessResult::Remove;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<18>(Ptr::new(rt::literal(b"> base not elided\0")));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        if !self.data.try_get_candidate_inlined_allocation(node.receiver_input().node(), -1).is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<54>(Ptr::new(rt::literal(b"> vobj must have the right map, so removing CheckMaps\0")));
            }
            return ProcessResult::Remove;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<18>(Ptr::new(rt::literal(b"> base not elided\0")));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<9>(Ptr::new(rt::literal(b"Process \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        if !self.data.try_get_candidate_inlined_allocation(node.receiver_input().node(), -1).is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<54>(Ptr::new(rt::literal(b"> vobj must have the right map, so removing CheckMaps\0")));
            }
            return ProcessResult::Remove;
        }
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<18>(Ptr::new(rt::literal(b"> base not elided\0")));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_maps_(&self, node: Ptr<CheckMaps>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.process_check_maps_check_maps(node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration(
        &self,
        node: Ptr<CheckMapsWithMigration>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_migration(node)
    }

    #[inline]
    pub unsafe fn process_check_maps_with_migration_and_deopt(
        &self,
        node: Ptr<CheckMapsWithMigrationAndDeopt>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_check_maps_check_maps_with_migration_and_deopt(node)
    }

    #[inline]
    pub unsafe fn process_assume_map(&self, node: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult {
        if !self.data.try_get_candidate_inlined_allocation(node.object_input().node(), -1).is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<49>(Ptr::new(rt::literal(b"> Input has been removed, so removing AssumeMaps\0")));
            }
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        base: Ptr<ValueNode>,
        offset: i32,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<17>(Ptr::new(rt::literal(b"ProcessLoad for \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let alloc_ = self.data.try_get_candidate_inlined_allocation(base, -1);
        if !alloc_.is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<42>(Ptr::new(rt::literal(b"> will remove because base is candidate: \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                        alloc_.base.base.base.base.base.base.p(),
                        false,
                        false,
                    )));
            }
            let addr = ObjectField { base: alloc_, offset };
            if !RawHashSetKey::contains::<ObjectField, map_slot_type<ObjectField, Key>>(
                &*self.keys_mappings(),
                addr.p(),
            ) {
                // All fields should be initialized. If this field isn't initialized, it
                // means that this node is unreachable.
                // TODO(dmercadier): emit an Abort and terminate the current block. For
                // now I just replace this unreachable node with an identity to a
                // Constant for simplicity.
                let dummy_cst: Ptr<ValueNode> = match ValueNode::value_representation(&*node) {
                    ValueRepresentation::Tagged => self.data.graph.get_smi_constant(0).base.base.base.base.p(),
                    ValueRepresentation::Int32 => self.data.graph.get_int32_constant(0).cast(),
                    ValueRepresentation::Uint32 => self.data.graph.get_uint32_constant(0).cast(),
                    ValueRepresentation::Float64 => self.data.graph.get_float64_constant(0.0).base.base.base.base.p(),
                    ValueRepresentation::HoleyFloat64 => {
                        self.data.graph.get_float64_constant(0.0).base.base.base.base.p()
                    }
                    ValueRepresentation::IntPtr => self.data.graph.get_int_ptr_constant(0).base.base.base.base.p(),
                    ValueRepresentation::RawPtr | ValueRepresentation::None => unreachable!(),
                };
                NodeBase::overwrite_with_identity_to(&*node, dummy_cst);
                return ProcessResult::Revisit;
            }
            // DCHECK(keys_mappings().contains(addr));
            let key = *raw_hash_map::<RawHashSetKey>::at_mut::<ObjectField>(&*self.keys_mappings(), addr.p());
            let replacement = self.data.get_field_value(key);
            if replacement.is_null() || replacement.value_representation() != ValueNode::value_representation(&*node) {
                // We have to be in unreachable code. Replacing by a DeadValue node
                // instead to avoid mismatches in the graph.
                // Note that this may sound a  bit risky: the mismatch could be because
                // of a bug in the escape analysis. However, even if this is the case,
                // inserting a DeadValue will lead to a reliable crash during compiling
                // (it it reaches the Turbolev graph builder) or at runtime (if it
                // reaches the MaglevGraphOptimizer, which will replace it by an
                // Unreachable).
                NodeBase::overwrite_with_with_new_opcode(
                    &*node,
                    Opcode::DeadValue,
                    OptionalOpProperties::from_value(OpProperties::for_value_representation(
                        ValueNode::value_representation(&*node),
                    )),
                );
                return ProcessResult::Revisit;
            }
            if !self.is_still_in_the_graph(replacement) {
                // {replacement} isn't in the graph anymore, so we don't overwrite the
                // current node with an Identity to it. It might be tempting to kill the
                // current node (with a ClearInput and overwrite_with<Dead>), but this
                // would lead to issues down the line since it can still have uses that
                // will want to inspect it to know what to do (for instance, if it's
                // used in an AssumeMap, the AssumeMap will look at what this node is in
                // order to know if it should be elided or not).
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<20>(Ptr::new(rt::literal(b"> Actually removing\0")));
                }
                return ProcessResult::Remove;
            }
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<28>(Ptr::new(rt::literal(b"> overwriting with Identity\0")));
            }
            NodeBase::overwrite_with::<Identity, { NodeBase::OPCODE_OF_IDENTITY as u16 }, Identity>(&*node);
            NodeBase::change_input(&*node, 0, replacement);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        base: Ptr<ValueNode>,
        offset: i32,
    ) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<17>(Ptr::new(rt::literal(b"ProcessLoad for \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        let alloc_ = self.data.try_get_candidate_inlined_allocation(base, -1);
        if !alloc_.is_null() {
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<42>(Ptr::new(rt::literal(b"> will remove because base is candidate: \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                    .shl(self.labeller().node_id(alloc_.base.base.base.base.base.base.p()))
                    .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                    .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(
                        alloc_.base.base.base.base.base.base.p(),
                        false,
                        false,
                    )));
            }
            let addr = ObjectField { base: alloc_, offset };
            if !self.keys_mappings().contains::<ObjectField, map_slot_type<ObjectField, Key>>(addr.p()) {
                // All fields should be initialized. If this field isn't initialized, it
                // means that this node is unreachable.
                // TODO(dmercadier): emit an Abort and terminate the current block. For
                // now I just replace this unreachable node with an identity to a
                // Constant for simplicity.
                let dummy_cst: Ptr<ValueNode> = match node.cast::<ValueNode>().value_representation() {
                    ValueRepresentation::Tagged => self.data.graph.get_smi_constant(0).base.base.base.base.p(),
                    ValueRepresentation::Int32 => self.data.graph.get_int32_constant(0).cast(),
                    ValueRepresentation::Uint32 => self.data.graph.get_uint32_constant(0).cast(),
                    ValueRepresentation::Float64 => self.data.graph.get_float64_constant(0.0).base.base.base.base.p(),
                    ValueRepresentation::HoleyFloat64 => {
                        self.data.graph.get_float64_constant(0.0).base.base.base.base.p()
                    }
                    ValueRepresentation::IntPtr => self.data.graph.get_int_ptr_constant(0).base.base.base.base.p(),
                    ValueRepresentation::RawPtr | ValueRepresentation::None => unreachable!(),
                };
                node.cast::<NodeBase>().overwrite_with_identity_to(dummy_cst);
                return ProcessResult::Revisit;
            }
            // DCHECK(keys_mappings().contains(addr));
            let key = *self.keys_mappings().at_mut::<ObjectField>(addr.p());
            let replacement = self.data.get_field_value(key);
            if replacement.is_null()
                || replacement.value_representation() != node.cast::<ValueNode>().value_representation()
            {
                // We have to be in unreachable code. Replacing by a DeadValue node
                // instead to avoid mismatches in the graph.
                // Note that this may sound a  bit risky: the mismatch could be because
                // of a bug in the escape analysis. However, even if this is the case,
                // inserting a DeadValue will lead to a reliable crash during compiling
                // (it it reaches the Turbolev graph builder) or at runtime (if it
                // reaches the MaglevGraphOptimizer, which will replace it by an
                // Unreachable).
                node.cast::<NodeBase>().overwrite_with_with_new_opcode(
                    Opcode::DeadValue,
                    OptionalOpProperties::from_value(OpProperties::for_value_representation(
                        node.cast::<ValueNode>().value_representation(),
                    )),
                );
                return ProcessResult::Revisit;
            }
            if !self.is_still_in_the_graph(replacement) {
                // {replacement} isn't in the graph anymore, so we don't overwrite the
                // current node with an Identity to it. It might be tempting to kill the
                // current node (with a ClearInput and overwrite_with<Dead>), but this
                // would lead to issues down the line since it can still have uses that
                // will want to inspect it to know what to do (for instance, if it's
                // used in an AssumeMap, the AssumeMap will look at what this node is in
                // order to know if it should be elided or not).
                if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                    rt::object!(t = TraceLogger::construct(self.tracer));
                    t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                        .shl_i8::<20>(Ptr::new(rt::literal(b"> Actually removing\0")));
                }
                return ProcessResult::Remove;
            }
            if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                    .shl_i8::<28>(Ptr::new(rt::literal(b"> overwriting with Identity\0")));
            }
            node.cast::<NodeBase>().overwrite_with::<Identity, { NodeBase::OPCODE_OF_IDENTITY as u16 }, Identity>();
            node.cast::<NodeBase>().change_input(0, replacement);
            return ProcessResult::Revisit;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<32>(Ptr::new(rt::literal(b"Nothing to do for regular node \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node.cast()))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node.cast(), false, false)));
        }
        // TODO(dmercadier): it would be nice to clear unused nodes, but it's not
        // necessarily trivial, since for instance a HeapConstant could be unused
        // when processed in the Process(HeapConstant*) call but then we could add a
        // use for it when emitting a FrameState later on (if it's a Map for
        // instance).

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_tagged_field(
        &self,
        node: Ptr<LoadTaggedField>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.process_load(node, node.value_input().node(), (*node).offset())
    }

    #[inline]
    pub unsafe fn process_load_float64(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.process_load(node, node.value_input().node(), (*node).offset())
    }

    #[inline]
    pub unsafe fn process_load_fixed_double_array_element(
        &self,
        node: Ptr<LoadFixedDoubleArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let cst =
            node.index_input().node().try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>();
        if !cst.is_null() {
            let offset = <PrimitiveArrayBase<FixedDoubleArray, f64>>::offset_of_element_at(cst.value());
            return self.process_load_load_fixed_double_array_element(node, node.elements_input().node(), offset);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_load_fixed_array_element(
        &self,
        node: Ptr<LoadFixedArrayElement>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // This overload doesn't do anything special but is needed in order to keep
        // the overloads in sync with the CandidateAnalyzer.
        self.process_node_node_base(node.base.base.base.base.base.base.p(), state)
    }

    #[inline]
    pub unsafe fn is_still_in_the_graph(&self, node: Ptr<ValueNode>) -> bool {
        if !self.data.try_get_candidate_inlined_allocation(node, -1).is_null() {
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
        &self,
        node: Ptr<BranchIfReferenceEqual>,
        p2: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let left_alloc = self.data.try_get_candidate_inlined_allocation(node.left_input().node(), -1);
        let right_alloc = self.data.try_get_candidate_inlined_allocation(node.right_input().node(), -1);
        if left_alloc.is_null() && right_alloc.is_null() {
            return ProcessResult::Continue;
        }
        let target: Ptr<BasicBlock> = if !left_alloc.is_null() && !right_alloc.is_null() {
            // Both left and right inputs were elided, checking if they are the same
            // object or not.
            if left_alloc == right_alloc { node.if_true() } else { node.if_false() }
        } else {
            // Only one input was elided ==> they can't be the same object.
            node.if_false()
        };
        node.overwrite_with::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }, NodeBase>();
        (*node).cast_mut::<Jump>().set_target(target);
        // The graph is in split-edge form, so {target} has no other predecessor.
        (*node).cast_mut::<Jump>().set_predecessor_id(0);
        // EscapeAnalysisPhase removes the side that isn't taken any more.
        self.data.graph.set_may_have_unreachable_blocks(true);
        ProcessResult::Revisit
    }

    #[inline]
    pub unsafe fn process_phi(&self, phi: Ptr<Phi>, p2: Ptr<ProcessingState>) -> ProcessResult {
        // Nothing to do since we don't elide nodes that flow into Phis (yet).
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_node_node_base(&self, node: Ptr<NodeBase>, state: Ptr<ProcessingState>) -> ProcessResult {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<32>(Ptr::new(rt::literal(b"Nothing to do for regular node \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"n\0")))
                .shl(self.labeller().node_id(node))
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl_2::<Ptr<PrintNode>>(Ptr::to(&mut PrintNode::new(node, false, false)));
        }
        // TODO(dmercadier): it would be nice to clear unused nodes, but it's not
        // necessarily trivial, since for instance a HeapConstant could be unused
        // when processed in the Process(HeapConstant*) call but then we could add a
        // use for it when emitting a FrameState later on (if it's a Map for
        // instance).

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn candidates(&self) -> Ptr<Candidates> { self.data.candidates.p() }

    #[inline]
    pub unsafe fn keys_mappings(&self) -> Ptr<ZoneAbslFlatHashMapKey> { self.data.keys_mappings.p() }

    #[inline]
    pub unsafe fn labeller(&self) -> Ptr<MaglevGraphLabeller> { self.data.labeller() }
}

rt::forward!(Elider as ProcessLoadTaggedField<InlinedAllocation>: process(&self, node: Ptr<InlinedAllocation>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(Elider as ProcessLoadTaggedField<StoreMap>: process(&self, node: Ptr<StoreMap>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_map);
rt::forward!(Elider as ProcessLoadTaggedField<StoreTaggedFieldNoWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldNoWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_no_write_barrier);
rt::forward!(Elider as ProcessLoadTaggedField<StoreTaggedFieldWithWriteBarrier>: process(&self, node: Ptr<StoreTaggedFieldWithWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_tagged_field_with_write_barrier);
rt::forward!(Elider as ProcessLoadTaggedField<StoreFixedArrayElementNoWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementNoWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_no_write_barrier);
rt::forward!(Elider as ProcessLoadTaggedField<StoreFixedArrayElementWithWriteBarrier>: process(&self, node: Ptr<StoreFixedArrayElementWithWriteBarrier>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_array_element_with_write_barrier);
rt::forward!(Elider as ProcessLoadTaggedField<StoreFixedDoubleArrayElement>: process(&self, node: Ptr<StoreFixedDoubleArrayElement>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_fixed_double_array_element);
rt::forward!(Elider as ProcessLoadTaggedField<StoreInt32>: process(&self, node: Ptr<StoreInt32>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_int32);
rt::forward!(Elider as ProcessLoadTaggedField<StoreFloat64>: process(&self, node: Ptr<StoreFloat64>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_store_float64);
rt::forward!(Elider as ProcessLoadTaggedField<AssertEscapeAnalysisElided>: process(&self, node: Ptr<AssertEscapeAnalysisElided>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assert_escape_analysis_elided);
rt::forward!(Elider as ProcessCheckMapsWithMigration<CheckMaps>: process(&self, node: Ptr<CheckMaps>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_);
rt::forward!(Elider as ProcessCheckMapsWithMigration<CheckMapsWithMigration>: process(&self, node: Ptr<CheckMapsWithMigration>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_migration);
rt::forward!(Elider as ProcessCheckMapsWithMigration<CheckMapsWithMigrationAndDeopt>: process(&self, node: Ptr<CheckMapsWithMigrationAndDeopt>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_check_maps_with_migration_and_deopt);
rt::forward!(Elider as ProcessLoadTaggedField<AssumeMap>: process(&self, node: Ptr<AssumeMap>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_assume_map);
rt::forward!(Elider as ProcessLoadTaggedField<LoadTaggedField>: process(&self, node: Ptr<LoadTaggedField>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_tagged_field);
rt::forward!(Elider as ProcessLoadTaggedField<LoadFloat64>: process(&self, node: Ptr<LoadFloat64>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_float64);
rt::forward!(Elider as ProcessLoadTaggedField<LoadFixedDoubleArrayElement>: process(&self, node: Ptr<LoadFixedDoubleArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_double_array_element);
rt::forward!(Elider as ProcessLoadTaggedField<LoadFixedArrayElement>: process(&self, node: Ptr<LoadFixedArrayElement>, state: Ptr<ProcessingState>) -> ProcessResult = Self::process_load_fixed_array_element);
rt::forward!(Elider as ProcessLoadTaggedField<BranchIfReferenceEqual>: process(&self, node: Ptr<BranchIfReferenceEqual>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_branch_if_reference_equal);
rt::forward!(Elider as ProcessLoadTaggedField<Phi>: process(&self, phi: Ptr<Phi>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_phi);

/// The main part of the eliding is done by the Elider processor, but it's called
/// through EliderWrapper which takes care of opening and closing memory
/// snapshots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldValuesRestorer {
    pub data: Ptr<EscapeAnalysisData>,
    pub tracer: Tracer,
}

impl FieldValuesRestorer {
    #[inline]
    pub unsafe fn new(data: Ptr<EscapeAnalysisData>) -> Self {
        Self { data, tracer: Tracer::new(data.compilation_info) }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        HashEqEq<Ptr<NodeBase>>: CallWithValue<NodeBase, NodeT, Ptr<NodeT>>,
        HashEqHash<Ptr<NodeBase>>: HashWithSeed_2<NodeT, Ptr<NodeT>>,
    {
        if self
            .snapshots()
            .contains::<Ptr<NodeT>, map_slot_type<Ptr<NodeBase>, SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>>(
                node.p(),
            )
        {
            if !self.field_values().is_sealed() {
                self.field_values().seal();
            }
            // DCHECK(snapshots().contains(node));
            let snapshot = *self.snapshots().at_mut::<Ptr<NodeT>>(node.p());
            self.field_values()
                .start_new_snapshot_snapshot_table_snapshot(snapshot, Ptr::to(&mut NoChangeCallback { _empty: 0 }));
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn field_values(&self) -> Ptr<FieldValuesTable> { self.data.field_values.p() }

    #[inline]
    pub unsafe fn snapshots(&self) -> Ptr<ZoneAbslFlatHashMapSnapshotTableSnapshot> { self.data.snapshots.p() }
}

impl EscapeAnalysis {
    /// Actually does the eliding of objects that can be escape-analyzed away.
    pub unsafe fn elide_candidates(&self) {
        if self.tracer.info().flags().trace_escape_analysis && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<19>(Ptr::new(rt::literal(b"[escape-analysis] \0")))
                .shl_i8::<34>(Ptr::new(rt::literal(b"\n\nEscapeAnalysis::ElideCandidates\0")));
        }
        // This phase will clone the deopt frames, thus rendering the recorded deopt
        // frames in the graph stale. DeoptFrameUpdater records the new ones.
        self.data.graph.clear_recorded_frames();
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
        let processor = GraphProcessor::<NodeMultiProcessor3<FieldValuesRestorer, Elider, DeoptFrameUpdater>>::new_2(
            FieldValuesRestorer::new(self.data.p()),
            Elider::new(self.data.p()),
            DeoptFrameUpdater::new(self.data.p()),
        );
        processor.process_graph(self.data.graph);
    }
}

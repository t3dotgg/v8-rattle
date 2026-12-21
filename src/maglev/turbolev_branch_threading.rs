// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/turbolev-branch-threading.cc, src/maglev/turbolev-branch-threading.h

use crate::lib::algorithm::{find, remove_if_ptr, sort_2};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::distance;
use crate::lib::optional::optional_2;
use crate::lib::utility::pair;
use crate::src::base::container_utils::contains_basic_block;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::check_ne;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::Vector;
use crate::src::common::operation::Operation;
use crate::src::compiler::heap_refs::OptionalJSFunctionRef;
use crate::src::copies::lib::optional::{eq_root_index, eq_value_root_index};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_interpreter_frame_state::{CompactInterpreterFrameState, MergePointInterpreterFrameState};
use crate::src::maglev::maglev_ir::{
    AllocationBlock, BasicBlockRef, BranchControlNode, BranchIfInt32Compare, BranchIfRootConstant, DeoptFrame,
    FrameType, HeapConstant, InlinedAllocation, Int32Constant, Jump, Node, NodeBase, Opcode, Phi, RootConstant,
    SmiConstant, UnconditionalControlNode, ValueNode, VirtualObject, VirtualObjectList, from_constant_to_bool,
};
use crate::src::maglev::maglev_node_type::{NodeType, NodeTypeIsVariant, node_type, node_type_is};
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer};
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapI32Phi, FlatHashMapPhiPair, FlatHashMapPolicy, FlatHashMapValueNodePhi,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetValueNodeAllocator};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorPhiFlatHashMapPolicyI32, RawHashSetIteratorPhiPair, RawHashSetPhi, eq_2, ne_2, raw_hash_set_2,
};
use rt::{Place as _, Ptr, Text as _};

/// A merge that is directly followed by a branch on one of its Phis throws away
/// what its predecessors know: often some of them come with a constant for this
/// Phi. This is how inlined predicates look like ("return true" on one path and
/// "return false" on another one), and the {done} of an inlined iterator. Here,
/// such predecessors get to jump directly to where the branch would go:
///
///   P0:      P1:      P2:            P0:      P1:      P2:
///     \       |       /                \       |        |
///      \      |      /                  \      |        |
///   M: x = Phi(true, true, false)        \     |        |
///      y = Phi(a, b, c)            =>     N0:           N1:
///      Branch x                             y' = Phi(a, b)
///       /        \                          |           |
///      T          F                         T           F   (y is c)
///
/// Predecessors for which the outcome isn't known keep going through M.
///
/// This removes the merge and the branch, and what depended on {y} in F now
/// uses {c}. The latter is why this isn't left to Turboshaft, which knows how to
/// clone a block into its predecessors: types and representations of Phis are
/// chosen in Turbolev's frontend. In a for-of loop over an array, for instance,
/// {y} is the index of the next element, and {a} is the 2^32-1 that marks
/// iterators which are done.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchThreader {
    pub graph: Ptr<Graph>,
    pub tracer: Tracer,
    /// For each Phi the index of its last entry in {uses}.
    pub last_use: FlatHashMapI32Phi,
    pub uses: ZoneVector<BranchThreaderUse>,
    /// For the current candidate, by block id: the block that decides what the
    /// Phis of the merge are in a block. This is a target of the branch, or a
    /// merge behind it that can be reached from both. Null in blocks that aren't
    /// dominated by the branch.
    pub definitions: ZoneVector<Ptr<BasicBlock>>,
    pub rejoined: FlatHashMapPhiPair,
    pub pending: SmallVector<PendingPhi, 8>,
    /// Merges to look at.
    pub worklist: ZoneVector<Ptr<BasicBlock>>,
    /// Values whose definition doesn't dominate all blocks anymore that it used
    /// to dominate.
    pub bypassed_values: FlatHashSetValueNodeAllocator,
}

impl BranchThreader {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.bypassed_values.destroy();
        self.pending.destroy();
        self.rejoined.destroy::<24>();
        self.last_use.destroy::<16>();
    }
}

/// A merge together with the branch behind it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchThreaderCandidate {
    pub merge: Ptr<BasicBlock>,
    pub branch: Ptr<BranchControlNode>,
    /// The Phi of {merge} that {branch} looks at.
    pub condition: Ptr<Phi>,
    /// From {merge} to the block of {branch}, both included.
    pub blocks: SmallVector<Ptr<BasicBlock>, 4>,
}

impl rt::Destroy for BranchThreaderCandidate {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchThreaderCandidate) { BranchThreaderCandidate::destroy(&*this) }
}

/// What happens on one side of the branch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchThreaderSide {
    /// Where the branch goes to.
    pub target: Ptr<BasicBlock>,
    /// Predecessors of the merge that always go to this side.
    pub predecessors: SmallVector<i32, 4>,
    /// The new merge of {predecessors}, and maybe of the branch itself. Null if
    /// there aren't {predecessors}.
    pub new_merge: Ptr<BasicBlock>,
    /// Between the branch and {new_merge}. Null if the branch never gets here.
    pub edge_split: Ptr<BasicBlock>,
    /// What the Phis of the old merge are behind {new_merge}.
    pub values: FlatHashMapValueNodePhi,
}

impl rt::Destroy for BranchThreaderSide {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchThreaderSide) { BranchThreaderSide::destroy(&*this) }
}

/// An entry in the list of uses of a Phi.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchThreaderUse {
    pub node: Ptr<NodeBase>,
    /// The block of {node}. Null for Phis, which use their inputs in the
    /// predecessors of their block.
    pub block: Ptr<BasicBlock>,
    pub next: i32,
}

/// The Phis that merge the values of both sides again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingPhi {
    pub original: Ptr<Phi>,
    pub phi: Ptr<Phi>,
    pub block: Ptr<BasicBlock>,
}

impl BranchThreaderCandidate {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().merge = Ptr::null();
        self.m().branch = Ptr::null();
        self.m().condition = Ptr::null();
        self.blocks.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.blocks.destroy(); }
}

impl BranchThreaderSide {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().target = Ptr::null();
        self.predecessors.construct();
        self.m().new_merge = Ptr::null();
        self.m().edge_split = Ptr::null();
        self.m().values = FlatHashMapValueNodePhi::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.values.destroy::<16>();
        self.predecessors.destroy();
    }
}

impl BranchThreader {
    #[inline]
    pub unsafe fn definition(&self, block: Ptr<BasicBlock>) -> Ptr<Ptr<BasicBlock>> {
        self.definitions.index_mut(block.id() as usize)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }
}

impl rt::Destroy for BranchThreader {
    #[inline(always)]
    unsafe fn destroy(this: *mut BranchThreader) { BranchThreader::destroy(&*this) }
}

/// Calls {f} with all values in the frames of a deopt point, including those in
/// its virtual objects.
pub unsafe fn for_each_frame_value(top_frame: Ptr<DeoptFrame>, f: impl Fn(Ptr<ValueNode>) + Copy) {
    let mut frame = top_frame;
    while !frame.is_null() {
        match frame.type_() {
            FrameType::InterpretedFrame => {
                let interpreted = frame.as_interpreted_mut();
                f(interpreted.closure());
                interpreted.frame_state().for_each_value(
                    interpreted.unit(),
                    move |value: Ptr<ValueNode>, _: Register| {
                        f(value);
                    },
                );
            }
            FrameType::InlinedArgumentsFrame => {
                let inlined = frame.as_inlined_arguments_mut();
                f(inlined.closure());
                let range = inlined.arguments();
                for value in rt::values(range.begin(), range.end()) {
                    f(value);
                }
            }
            FrameType::ConstructInvokeStubFrame => {
                let construct = frame.as_construct_stub_mut();
                f(construct.receiver());
                f(construct.context());
            }
            FrameType::BuiltinContinuationFrame => {
                let continuation = frame.as_builtin_continuation_mut();
                let range = continuation.parameters();
                for value in rt::values(range.begin(), range.end()) {
                    f(value);
                }
                f(continuation.context());
            }
        }
        frame = frame.parent_mut();
    }
    let range = top_frame.get_virtual_objects();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let object = *begin.deref();
        let mut i: i32 = 0;
        while i < object.slot_count() {
            f(object.get_by_index(i as u32));
            i += 1;
        }
        begin.inc();
    }
}

/// Copies the frames of a deopt point, together with their virtual objects.
/// Frames can be shared by several nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameCloner {
    pub graph: Ptr<Graph>,
    pub map_value: FunctionRef<unsafe fn(usize, *mut ValueNode) -> *mut ValueNode>,
    pub virtual_objects: VirtualObjectList,
    pub needs_virtual_objects: bool,
}

impl FrameCloner {
    #[inline]
    pub unsafe fn new(
        graph: Ptr<Graph>,
        map_value: FunctionRef<unsafe fn(usize, *mut ValueNode) -> *mut ValueNode>,
    ) -> Self {
        Self { graph, map_value, virtual_objects: VirtualObjectList::new(), needs_virtual_objects: false }
    }

    #[inline]
    pub unsafe fn clone(&self, frame: Ptr<DeoptFrame>) -> Ptr<DeoptFrame> {
        self.m().virtual_objects = self.clone_virtual_objects(frame.get_virtual_objects());
        self.m().needs_virtual_objects = true;
        self.clone_frame(frame)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }

    #[inline]
    pub unsafe fn clone_virtual_objects(&self, source: VirtualObjectList) -> VirtualObjectList {
        rt::object!(SmallVector<Ptr<VirtualObject>, 8>, clones = <SmallVector<Ptr<VirtualObject>, 8>>::construct());
        let begin = source.begin();
        let end = source.end();
        while begin.ne(end) {
            let object = *begin.deref();
            let clone = (*object).clone(self.zone(), move |value: Ptr<ValueNode>| self.map_value(value));
            if self.graph.has_graph_labeller() {
                self.graph.graph_labeller().register_node(clone.cast());
            }
            clones.push_back(clone);
            begin.inc();
        }
        let result = VirtualObjectList::new();
        // {Add} puts objects at the front.
        while !clones.empty() {
            result.add(*clones.back_mut());
            clones.pop_back(1);
        }
        result
    }

    #[inline]
    pub unsafe fn map_value(&self, value: Ptr<ValueNode>) -> Ptr<ValueNode> {
        if value.is_null() {
            return Ptr::null();
        }
        let mapped = self.map_value.call_value_node_fn(value);
        // The original keeps its uses, since other nodes may share it.
        mapped.add_use();
        mapped
    }

    #[inline]
    pub unsafe fn clone_frame(&self, frame: Ptr<DeoptFrame>) -> Ptr<DeoptFrame> {
        // The virtual objects of a deopt point belong to the first interpreted
        // frame from the top.
        let mut last_virtual_object: Ptr<VirtualObject> = Ptr::null();
        if matches!(frame.type_(), FrameType::InterpretedFrame) {
            last_virtual_object = if self.needs_virtual_objects {
                self.virtual_objects.head()
            } else {
                frame.as_interpreted_mut().last_virtual_object()
            };
            self.m().needs_virtual_objects = false;
        }
        let parent: Ptr<DeoptFrame> =
            if !frame.parent_mut().is_null() { self.clone_frame(frame.parent_mut()) } else { Ptr::null() };
        match frame.type_() {
            FrameType::InterpretedFrame => {
                let source = frame.as_interpreted_mut();
                let state =
                    self.zone().make(CompactInterpreterFrameState::new(source.unit(), source.frame_state().liveness()));
                state.for_each_value_mut(source.unit(), move |value: Ptr<Ptr<ValueNode>>, reg: Register| {
                    *value.m() = self.map_value(source.frame_state().get_value_of(reg, source.unit()));
                });
                let object = self.zone();
                let p = source.unit();
                let a = self.map_value(source.closure());
                object
                    .make_interpreted_deopt_frame(
                        p,
                        state,
                        a,
                        last_virtual_object,
                        source.bytecode_position(),
                        source.source_position(),
                        parent,
                    )
                    .cast()
            }
            FrameType::InlinedArgumentsFrame => {
                let source = frame.as_inlined_arguments_mut();
                let object = self.zone();
                let p = source.unit();
                let a = source.bytecode_position();
                let a_2 = self.map_value(source.closure());
                let a_3 = self.map_values(source.arguments());
                object.make_inlined_arguments_deopt_frame(p, a, a_2, a_3, parent).cast()
            }
            FrameType::ConstructInvokeStubFrame => {
                let source = frame.as_construct_stub_mut();
                let object = self.zone();
                let p = source.unit();
                let a = source.source_position();
                let a_2 = self.map_value(source.receiver());
                let a_3 = self.map_value(source.context());
                object.make_construct_invoke_stub_deopt_frame(p, a, a_2, a_3, parent).cast()
            }
            FrameType::BuiltinContinuationFrame => {
                let source = frame.as_builtin_continuation_mut();
                let object = self.zone();
                let p = source.builtin_id();
                let a = self.map_values(source.parameters());
                let a_2 = self.map_value(source.context());
                let a_3 = if source.is_javascript() {
                    OptionalJSFunctionRef::from_ref_js_function_ref(source.javascript_target())
                } else {
                    OptionalJSFunctionRef::new()
                };
                object.make_builtin_continuation_deopt_frame(*p, a, a_2, a_3, parent).cast()
            }
        }
    }

    #[inline]
    pub unsafe fn map_values(&self, source: Vector<Ptr<ValueNode>>) -> Vector<Ptr<ValueNode>> {
        let result = self.zone().clone_vector(source);
        for value in rt::each(result.begin(), result.end()) {
            *value.m() = self.map_value(*value);
        }
        result
    }
}

/// Phis that a branch can be threaded through. The values of the others come
/// from a backedge or from the frame states of throwing nodes.
pub unsafe fn is_phi_of_regular_merge(phi: Ptr<Phi>) -> bool { !phi.is_exception_phi() && !phi.merge_state().is_loop() }

pub unsafe fn compare_int32(operation: Operation, left: i32, right: i32, result: Ptr<bool>) -> bool {
    match operation {
        Operation::Equal | Operation::StrictEqual => {
            *result.m() = left == right;
            true
        }
        Operation::LessThan => {
            *result.m() = left < right;
            true
        }
        Operation::LessThanOrEqual => {
            *result.m() = left <= right;
            true
        }
        Operation::GreaterThan => {
            *result.m() = left > right;
            true
        }
        Operation::GreaterThanOrEqual => {
            *result.m() = left >= right;
            true
        }
        _ => false,
    }
}

pub unsafe fn single_predecessor(block: Ptr<BasicBlock>) -> Ptr<BasicBlock> {
    if !block.has_state() {
        return block.predecessor();
    }
    if block.is_loop() || block.is_exception_handler_block() {
        return Ptr::null();
    }
    if block.predecessor_count() == 1 { block.predecessor_at(0) } else { Ptr::null() }
}

impl BranchThreader {
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.m().tracer = Tracer::new(graph.compilation_info());
        self.m().last_use = FlatHashMapI32Phi::new();
        self.m().uses = ZoneVector::<BranchThreaderUse>::new(graph.zone());
        self.m().definitions = ZoneVector::<Ptr<BasicBlock>>::new(graph.zone());
        self.m().rejoined = FlatHashMapPhiPair::new();
        self.pending.construct();
        self.m().worklist = ZoneVector::<Ptr<BasicBlock>>::new(graph.zone());
        self.m().bypassed_values = FlatHashSetValueNodeAllocator::new();
    }

    /// Nodes that don't have to be on the paths around the merge. They neither do
    /// anything nor have uses, except for those of an Identity, which stand for uses
    /// of its input.
    pub unsafe fn is_removable(node: Ptr<Node>) -> bool {
        if node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            return true;
        }
        let allocations = node.try_cast_mut::<AllocationBlock, { NodeBase::OPCODE_OF_ALLOCATION_BLOCK as u16 }>();
        if !allocations.is_null() {
            let range = allocations.allocation_list();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let allocation = *begin.deref();
                if !allocation.has_been_analysed() || !allocation.has_been_elided() {
                    return false;
                }
                begin.inc();
            }
            return true;
        }
        let allocation = node.try_cast_mut::<InlinedAllocation, { NodeBase::OPCODE_OF_INLINED_ALLOCATION as u16 }>();
        if !allocation.is_null() {
            return allocation.has_been_analysed() && allocation.has_been_elided();
        }
        let value = node.try_cast_mut_value_node();
        if !value.is_null() {
            return !value.is_used() && !node.properties().is_required_when_unused();
        }
        false
    }

    pub unsafe fn find_candidate(merge: Ptr<BasicBlock>, candidate: Ptr<BranchThreaderCandidate>) -> bool {
        if merge.is_dead() || !merge.has_state() || !merge.has_phi() {
            return false;
        }
        if merge.is_loop() || merge.is_exception_handler_block() {
            return false;
        }
        if merge.predecessor_count() < 2 {
            return false;
        }
        let max_blocks: i32 = 4;
        let mut block = merge;
        for _ in 0..max_blocks {
            let range = block.nodes();
            for node in rt::values(range.begin_mut(), range.end_mut()) {
                if !node.is_null() && !Self::is_removable(node) {
                    return false;
                }
            }
            candidate.blocks.push_back(block);
            let control = block.control_node();
            let branch = control.try_cast_mut_branch_control_node();
            if !branch.is_null() {
                let mut j: i32 = 0;
                while j < branch.input_count() {
                    'next: {
                        let phi = branch
                            .input_node_mut(j)
                            .unwrap_identities_mut()
                            .try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                        if phi.is_null() || phi.merge_state_mut() != merge.state() {
                            break 'next;
                        }
                        candidate.m().merge = merge;
                        candidate.m().branch = branch;
                        candidate.m().condition = phi;
                        return true;
                    }
                    j += 1;
                }
                return false;
            }
            let jump = control.try_cast_mut::<Jump, { NodeBase::OPCODE_OF_JUMP as u16 }>();
            if jump.is_null() {
                return false;
            }
            block = jump.target();
            if single_predecessor(block).is_null() || block.has_phi() {
                return false;
            }
        }
        false
    }

    /// The outcome of {branch} if {value} was in place of its condition.
    pub unsafe fn evaluate(
        &self,
        branch: Ptr<BranchControlNode>,
        condition: Ptr<ValueNode>,
        value: Ptr<ValueNode>,
    ) -> optional_2<bool> {
        let broker = self.graph.broker();
        let constant = value.try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>();
        if !constant.is_null() {
            if branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_INT32_TO_BOOLEAN_TRUE as u16 }>() {
                return optional_2::from_value(constant.value() != 0);
            }
            let compare =
                branch.try_cast_mut::<BranchIfInt32Compare, { NodeBase::OPCODE_OF_BRANCH_IF_INT32_COMPARE as u16 }>();
            if !compare.is_null() {
                let mut left = compare.input_node_mut(0).unwrap_identities_mut();
                let mut right = compare.input_node_mut(1).unwrap_identities_mut();
                if left == condition {
                    left = value;
                }
                if right == condition {
                    right = value;
                }
                let mut result = false;
                if left.is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>()
                    && right.is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>()
                    && compare_int32(
                        compare.operation(),
                        (*left).cast_mut::<Int32Constant>().value(),
                        (*right).cast_mut::<Int32Constant>().value(),
                        result.p(),
                    )
                {
                    return optional_2::from_value(result);
                }
            }
            return optional_2::new();
        }
        let is_smi = value.is::<{ NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>();
        let mut root = optional_2::<RootIndex>::new();
        if value.is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>() {
            root = optional_2::from_value((*value).cast_mut::<RootConstant>().index());
        } else if value.is::<{ NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>() {
            root = broker.find_root_index((*value).cast_mut::<HeapConstant>().object());
        } else if !is_smi {
            return optional_2::new();
        }
        // Below, {value} is a Smi, the root {root}, or an object that isn't a root.
        let is_undefined_or_null = eq_value_root_index(root.p(), Ptr::to(&mut RootIndex::UndefinedValue))
            || eq_value_root_index(root.p(), Ptr::to(&mut RootIndex::NullValue));
        match branch.opcode() {
            Opcode::BranchIfToBooleanTrue => {
                if is_smi {
                    return optional_2::from_value((*value).cast_mut::<SmiConstant>().value().ne(Smi::zero().base));
                }
                if is_undefined_or_null || eq_value_root_index(root.p(), Ptr::to(&mut RootIndex::FalseValue)) {
                    return optional_2::from_value(false);
                }
                if eq_value_root_index(root.p(), Ptr::to(&mut RootIndex::TrueValue)) {
                    return optional_2::from_value(true);
                }
                if value.is::<{ NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>() {
                    return optional_2::from_value(from_constant_to_bool(broker.local_isolate_or_isolate(), value));
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfRootConstant => optional_2::from_value(eq_value_root_index(
                root.p(),
                Ptr::to(&mut (*branch).cast_mut::<BranchIfRootConstant>().root_index()),
            )),
            Opcode::BranchIfUndefinedOrNull => optional_2::from_value(is_undefined_or_null),
            Opcode::BranchIfSmi => optional_2::from_value(is_smi),
            Opcode::BranchIfJSReceiver => {
                if is_smi
                    || is_undefined_or_null
                    || eq_value_root_index(root.p(), Ptr::to(&mut RootIndex::TrueValue))
                    || eq_value_root_index(root.p(), Ptr::to(&mut RootIndex::FalseValue))
                {
                    return optional_2::from_value(false);
                }
                let constant = value.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
                if !constant.is_null() {
                    return optional_2::from_value(constant.object().map(broker).is_js_receiver_map());
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfReferenceEqual => {
                let mut left = branch.input_node_mut(0).unwrap_identities_mut();
                let mut right = branch.input_node_mut(1).unwrap_identities_mut();
                let other: Ptr<ValueNode> = if left == condition { right } else { left };
                if other == value {
                    return optional_2::from_value(true);
                }
                let smi = other.try_cast_mut::<SmiConstant, { NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>();
                if !smi.is_null() {
                    return optional_2::from_value(
                        is_smi && smi.value().eq((*value).cast_mut::<SmiConstant>().value().base),
                    );
                }
                let other_root = other.try_cast_mut::<RootConstant, { NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>();
                if !other_root.is_null() {
                    return optional_2::from_value(eq_value_root_index(root.p(), Ptr::to(&mut other_root.index())));
                }
                let object = other.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
                if !object.is_null() {
                    if is_smi {
                        return optional_2::from_value(false);
                    }
                    let constant = value.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
                    if !constant.is_null() {
                        return optional_2::from_value(object.object().equals(constant.object().base));
                    }
                    return optional_2::from_value(eq_root_index(
                        root.p(),
                        Ptr::to(&mut broker.find_root_index(object.object())),
                    ));
                }
                optional_2::<bool>::new()
            }
            _ => optional_2::<bool>::new(),
        }
    }

    /// The outcome of {branch} for {value} behind the side {is_true} of {other}.
    pub unsafe fn evaluate_behind(
        &self,
        other: Ptr<BranchControlNode>,
        is_true: bool,
        branch: Ptr<BranchControlNode>,
        condition: Ptr<ValueNode>,
        value: Ptr<ValueNode>,
    ) -> optional_2<bool> {
        if other.input_count() != 1 {
            return optional_2::new();
        }
        if other.input_node_mut(0).unwrap_identities_mut() != value {
            return optional_2::new();
        }
        let is_boolean = move || {
            node_type_is(value.get_static_type(self.graph.broker()), node_type::BOOLEAN, NodeTypeIsVariant::AllowNone)
        };
        match other.opcode() {
            Opcode::BranchIfToBooleanTrue => {
                if branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_TO_BOOLEAN_TRUE as u16 }>() {
                    return optional_2::from_value(is_true);
                }
                let test = branch
                    .try_cast_mut::<BranchIfRootConstant, { NodeBase::OPCODE_OF_BRANCH_IF_ROOT_CONSTANT as u16 }>();
                if !test.is_null() {
                    if matches!(test.root_index(), RootIndex::TrueValue) {
                        if !is_true {
                            return optional_2::from_value(false);
                        }
                        if is_boolean() {
                            return optional_2::from_value(true);
                        }
                    } else if matches!(test.root_index(), RootIndex::FalseValue) {
                        if is_true {
                            return optional_2::from_value(false);
                        }
                        if is_boolean() {
                            return optional_2::from_value(true);
                        }
                    }
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfRootConstant => {
                let root = (*other).cast_mut::<BranchIfRootConstant>().root_index();
                if is_true {
                    return self.evaluate(branch, condition, self.graph.get_root_constant(root).cast());
                }
                let test = branch
                    .try_cast_mut::<BranchIfRootConstant, { NodeBase::OPCODE_OF_BRANCH_IF_ROOT_CONSTANT as u16 }>();
                if !test.is_null() {
                    if test.root_index() == root {
                        return optional_2::from_value(false);
                    }
                }
                if matches!(root, RootIndex::TrueValue) && is_boolean() {
                    return self.evaluate(
                        branch,
                        condition,
                        self.graph.get_root_constant(RootIndex::FalseValue).cast(),
                    );
                }
                if matches!(root, RootIndex::FalseValue) && is_boolean() {
                    return self.evaluate(branch, condition, self.graph.get_root_constant(RootIndex::TrueValue).cast());
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfUndefinedOrNull => {
                if branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_UNDEFINED_OR_NULL as u16 }>() {
                    return optional_2::from_value(is_true);
                }
                if is_true
                    && (branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_TO_BOOLEAN_TRUE as u16 }>()
                        || branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_JS_RECEIVER as u16 }>()
                        || branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_SMI as u16 }>())
                {
                    return optional_2::from_value(false);
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfJSReceiver => {
                if branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_JS_RECEIVER as u16 }>() {
                    return optional_2::from_value(is_true);
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfSmi => {
                if branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_SMI as u16 }>() {
                    return optional_2::from_value(is_true);
                }
                optional_2::<bool>::new()
            }
            Opcode::BranchIfInt32ToBooleanTrue => {
                if branch.is::<{ NodeBase::OPCODE_OF_BRANCH_IF_INT32_TO_BOOLEAN_TRUE as u16 }>() {
                    return optional_2::from_value(is_true);
                }
                optional_2::<bool>::new()
            }
            _ => optional_2::<bool>::new(),
        }
    }

    /// Like Evaluate, but also with what is known about {value} because of the
    /// branches in front of {block}.
    pub unsafe fn evaluate_at_end_of(
        &self,
        mut block: Ptr<BasicBlock>,
        branch: Ptr<BranchControlNode>,
        condition: Ptr<ValueNode>,
        value: Ptr<ValueNode>,
    ) -> optional_2<bool> {
        let result = self.evaluate(branch, condition, value);
        if result.to_bool() {
            return result;
        }
        let max_blocks: i32 = 4;
        for _ in 0..max_blocks {
            let predecessor = single_predecessor(block);
            if predecessor.is_null() {
                return optional_2::new();
            }
            let other = predecessor.control_node().try_cast_mut_branch_control_node();
            if !other.is_null() {
                rt::dcheck!(other.if_true() != other.if_false());
                let result = self.evaluate_behind(other, other.if_true() == block, branch, condition, value);
                if result.to_bool() {
                    return result;
                }
            }
            block = predecessor;
        }
        optional_2::new()
    }

    pub unsafe fn add_use(&self, value: Ptr<ValueNode>, node: Ptr<NodeBase>, block: Ptr<BasicBlock>) {
        let phi = value.unwrap_identities_mut().try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if phi.is_null() || !is_phi_of_regular_merge(phi) {
            return;
        }
        let it = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Phi>, i32>>>::try_emplace_4::<
            Ptr<Phi>,
            i32,
            RawHashSetIteratorPhiFlatHashMapPolicyI32,
            i32,
            (),
        >(&self.last_use, phi.p(), Ptr::to(&mut -1))
        .first;
        if it.arrow().second >= 0 && self.uses.index_mut(it.arrow().second as usize).node == node {
            return;
        }
        self.uses.push_back(Ptr::to(&mut BranchThreaderUse { node, block, next: it.arrow().second }));
        it.arrow().m().second = (self.uses.size() as i32).wrapping_sub(1);
    }

    /// {f} may add uses.
    pub unsafe fn for_each_use(&self, phi: Ptr<Phi>, f: impl Fn(Ptr<NodeBase>, Ptr<BasicBlock>) + Copy) {
        let it = self.last_use.find_mut::<Ptr<Phi>, map_slot_type<Ptr<Phi>, i32>, HashEqHash<Ptr<Phi>>>(phi.p());
        if eq_2(it.p(), Ptr::to(&mut self.last_use.end_mut::<map_slot_type<Ptr<Phi>, i32>>())) {
            return;
        }
        let mut i = it.second;
        while i >= 0 {
            f(self.uses.index_mut(i as usize).node, self.uses.index_mut(i as usize).block);
            i = self.uses.index_mut(i as usize).next;
        }
    }

    pub unsafe fn collect_uses(&self) {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_dead() {
                continue;
            }
            block.for_each_node_and_control(move |node: Ptr<NodeBase>| {
                let user_block: Ptr<BasicBlock> =
                    if node.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() { Ptr::null() } else { block };
                let mut i: i32 = 0;
                while i < node.input_count() {
                    'next: {
                        let mut input = node.input_node_mut(i);
                        if input.is_null() {
                            break 'next;
                        }
                        if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                            // An Identity in a block that gets skipped wouldn't dominate all its
                            // uses anymore. What it stands for still does.
                            input = input.unwrap_identities_mut();
                            node.change_input(i, input);
                        }
                        self.add_use(input, node, user_block);
                    }
                    i += 1;
                }
                let add_frame_use = move |value: Ptr<ValueNode>| {
                    if !value.is_null() {
                        self.add_use(value, node, block);
                    }
                };
                if node.properties().has_eager_deopt_info() {
                    for_each_frame_value(node.eager_deopt_info_mut().top_frame_mut(), add_frame_use);
                }
                if node.properties().can_lazy_deopt() {
                    for_each_frame_value(node.lazy_deopt_info_mut().top_frame_mut(), add_frame_use);
                }
            });
        }
    }

    pub unsafe fn compute_definitions(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        if_true: Ptr<BranchThreaderSide>,
        if_false: Ptr<BranchThreaderSide>,
    ) -> bool {
        self.definitions.assign(self.graph.max_block_id() as usize, Ptr::to(&mut Ptr::null()));
        let blocks = self.graph.blocks();
        let mut it = find::<_, _, *mut BasicBlock>(blocks.begin_mut(), blocks.end_mut(), candidate.blocks.back());
        if it == blocks.end_mut() {
            return false;
        }
        it = it.add(1);
        while it != blocks.end_mut() {
            'next: {
                let block = *it;
                if block == if_true.target || block == if_false.target {
                    *self.definition(block).m() = block;
                    break 'next;
                }
                if !block.has_state() {
                    let predecessor = block.predecessor();
                    if !predecessor.is_null() {
                        *self.definition(block).m() = *self.definition(predecessor);
                    }
                    break 'next;
                }
                if block.is_exception_handler_block() {
                    break 'next;
                }
                // The backedge doesn't matter: a loop behind the branch can only be
                // reentered from blocks behind the branch.
                let count = block.predecessor_count().wrapping_sub(if block.is_loop() { 1 } else { 0 });
                let mut common: Ptr<BasicBlock> = Ptr::null();
                for i in 0..count {
                    let incoming = *self.definition(block.predecessor_at(i));
                    if incoming.is_null() {
                        common = Ptr::null();
                        break;
                    }
                    if common.is_null() {
                        common = incoming;
                    } else if common != incoming {
                        common = block;
                    }
                }
                if common == block && block.is_loop() {
                    common = Ptr::null();
                }
                *self.definition(block).m() = common;
            }
            it = it.add(1);
        }
        true
    }

    pub unsafe fn all_uses_are_covered(&self, candidate: Ptr<BranchThreaderCandidate>) -> bool {
        let mut covered = true;
        let range = candidate.merge.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            self.for_each_use(phi, {
                let covered = covered.p();
                move |node: Ptr<NodeBase>, block: Ptr<BasicBlock>| {
                    let user = node.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !user.is_null() {
                        let mut i: i32 = 0;
                        while i < user.input_count() {
                            'next: {
                                let input = user.input_node_mut(i);
                                if input.is_null() || input.unwrap_identities_mut() != phi.cast() {
                                    break 'next;
                                }
                                if (*self.definition(user.predecessor_at(i))).is_null() {
                                    *covered.m() = false;
                                }
                            }
                            i += 1;
                        }
                        return;
                    }
                    if block.is_dead() || contains_basic_block(candidate.blocks.p(), block.p()) {
                        return;
                    }
                    if (*self.definition(block)).is_null() {
                        *covered.m() = false;
                    }
                }
            });
            if !covered {
                return false;
            }
            begin.inc();
        }
        true
    }

    pub unsafe fn register_node(&self, node: Ptr<NodeBase>) {
        if self.graph.has_graph_labeller() {
            self.graph.graph_labeller().register_node(node);
        }
    }

    pub unsafe fn new_jump(&self, from: Ptr<BasicBlock>, to: Ptr<BasicBlock>, predecessor_id: i32) -> Ptr<Jump> {
        let mut ref_ = self.zone().make(BasicBlockRef::new());
        let jump = NodeBase::make_usize_with_arg_jump(self.zone(), 0, ref_.p());
        ref_.bind(to);
        jump.set_owner(from);
        jump.set_predecessor_id(predecessor_id);
        from.set_control_node(jump.base.base.base.base.base.p());
        self.register_node(jump.base.base.base.base.base.base.p());
        jump
    }

    pub unsafe fn create_new_merge(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        side: Ptr<BranchThreaderSide>,
        also_from_branch: bool,
    ) {
        if side.predecessors.empty() {
            return;
        }
        let old_state = candidate.merge.state();
        let known_count = side.predecessors.size() as i32;
        let count = known_count.wrapping_add(if also_from_branch { 1 } else { 0 });
        let predecessors = self.zone().allocate_array::<Ptr<BasicBlock>>(count as usize);
        for i in 0..known_count {
            *predecessors.offset(i as isize).m() =
                candidate.merge.predecessor_at(*side.predecessors.index_mut(i as usize));
        }
        if also_from_branch {
            side.m().edge_split = self.zone().make(BasicBlock::new(/* state */ Ptr::null(), self.zone()));
            *predecessors.offset(known_count as isize).m() = side.edge_split;
        }
        side.m().new_merge = self.zone().make(BasicBlock::new(
            MergePointInterpreterFrameState::new_for_peel(old_state.unit(), old_state, predecessors, count),
            self.zone(),
        ));
        side.new_merge.set_deferred(side.target.is_deferred());
        if also_from_branch {
            self.new_jump(side.edge_split, side.new_merge, known_count);
            side.edge_split.set_edge_split_block(*candidate.blocks.back());
            side.edge_split.set_deferred(side.target.is_deferred());
        }
    }

    pub unsafe fn set_input(&self, phi: Ptr<Phi>, index: i32, value: Ptr<ValueNode>) {
        phi.set_input(index, value);
        self.add_use(value, phi.base.base.p(), Ptr::null());
    }

    pub unsafe fn new_phi(&self, block: Ptr<BasicBlock>, original: Ptr<Phi>) -> Ptr<Phi> {
        let phi =
            NodeBase::make_usize_with_3_args::<Phi, Ptr<MergePointInterpreterFrameState>, Register, NodeType, _, _, _>(
                self.zone(),
                block.predecessor_count() as usize,
                Ptr::to(&mut block.state()),
                Ptr::to(&mut original.owner()),
                Ptr::to(&mut original.type_()),
            );
        phi.change_representation(original.cast::<ValueNode>().value_representation());
        let mut i: i32 = 0;
        while i < phi.input_count() {
            phi.initialize_input_null(i);
            i += 1;
        }
        block.add_phi(phi);
        self.register_node(phi.base.base.p());
        phi
    }

    pub unsafe fn value_behind(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        mut phi: Ptr<Phi>,
        side: Ptr<BranchThreaderSide>,
    ) -> Ptr<ValueNode> {
        if side.new_merge.is_null() {
            return phi.cast();
        }
        let it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>>::find_mut::<
            Ptr<Phi>,
            map_slot_type<Ptr<Phi>, Ptr<ValueNode>>,
            HashEqHash<Ptr<Phi>>,
        >(&side.values, phi.p());
        if ne_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>>::end_mut::<
                map_slot_type<Ptr<Phi>, Ptr<ValueNode>>,
            >(&side.values)),
        ) {
            return it.arrow().second;
        }
        let mut value = (if !side.edge_split.is_null() { phi } else { Ptr::<Phi>::null() }).cast::<ValueNode>();
        let mut is_same = true;
        for index in rt::values(side.predecessors.begin_mut(), side.predecessors.end_mut()) {
            let input = phi.input_node_mut(index).unwrap_identities_mut();
            if value.is_null() {
                value = input;
            }
            if value != input {
                is_same = false;
            }
        }
        if !is_same {
            let new_phi = self.new_phi(side.new_merge, phi);
            let mut i: i32 = 0;
            for index in rt::values(side.predecessors.begin_mut(), side.predecessors.end_mut()) {
                self.set_input(new_phi, i, phi.input_node_mut(index).unwrap_identities_mut());
                i = i.wrapping_add(1);
            }
            if !side.edge_split.is_null() {
                self.set_input(new_phi, i, phi.cast());
                i = i.wrapping_add(1);
            }
            rt::dcheck!(i == NodeBase::input_count(&*new_phi));
            value = new_phi.cast();
        }
        raw_hash_set_2::<FlatHashMapPolicy<Ptr<Phi>, Ptr<ValueNode>>>::emplace::<
            Ptr<Ptr<Phi>>,
            Ptr<Ptr<ValueNode>>,
            Ptr<ValueNode>,
            HashEqHash<Ptr<Phi>>,
        >(&side.values, phi.p(), value.p());
        value
    }

    /// What {phi} is at the end of {block}.
    pub unsafe fn value_at(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        phi: Ptr<Phi>,
        block: Ptr<BasicBlock>,
        if_true: Ptr<BranchThreaderSide>,
        if_false: Ptr<BranchThreaderSide>,
    ) -> Ptr<ValueNode> {
        let source = *self.definition(block);
        rt::dcheck!(!source.is_null());
        if source == if_true.target {
            return self.value_behind(candidate, phi, if_true);
        }
        if source == if_false.target {
            return self.value_behind(candidate, phi, if_false);
        }
        let pair { first: it, second: inserted } =
            raw_hash_map::<RawHashSetPhi>::try_emplace_2::<
                pair<Ptr<Phi>, Ptr<BasicBlock>>,
                Ptr<rt::c_void>,
                RawHashSetIteratorPhiPair,
                pair<Ptr<Phi>, Ptr<BasicBlock>>,
            >(&self.rejoined, Ptr::to(&mut pair::with_u1(phi, source)), Ptr::to(&mut Ptr::null()));
        if inserted {
            it.arrow().m().second = self.new_phi(source, phi);
            self.pending.push_back(PendingPhi { original: phi, phi: it.arrow().second, block: source });
        }
        it.arrow().second.cast()
    }

    pub unsafe fn fill_pending_phis(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        if_true: Ptr<BranchThreaderSide>,
        if_false: Ptr<BranchThreaderSide>,
    ) {
        while !self.pending.empty() {
            let pending = *self.pending.back_mut();
            self.pending.pop_back(1);
            let mut i: i32 = 0;
            while i < pending.phi.input_count() {
                self.set_input(
                    pending.phi,
                    i,
                    self.value_at(candidate, pending.original, pending.block.predecessor_at(i), if_true, if_false),
                );
                i += 1;
            }
        }
    }

    pub unsafe fn rewrite_uses_in_frames(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        node: Ptr<NodeBase>,
        block: Ptr<BasicBlock>,
        if_true: Ptr<BranchThreaderSide>,
        if_false: Ptr<BranchThreaderSide>,
    ) {
        let state = candidate.merge.state();
        let map_value = move |value: Ptr<ValueNode>| -> Ptr<ValueNode> {
            let phi = value.unwrap_identities_mut().try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
            if phi.is_null() || phi.merge_state_mut() != state {
                return value;
            }
            let mapped = self.value_at(candidate, phi, block, if_true, if_false);
            if mapped != phi.cast() {
                self.add_use(mapped, node, block);
            }
            mapped
        };
        let needs_update = move |frame: Ptr<DeoptFrame>| -> bool {
            let mut result = false;
            for_each_frame_value(frame, {
                let result = result.p();
                move |value: Ptr<ValueNode>| {
                    if !value.is_null() && !*result {
                        *result.m() = map_value(value) != value;
                    }
                }
            });
            result
        };
        if node.properties().has_eager_deopt_info() {
            let info = node.eager_deopt_info_mut();
            if needs_update(info.top_frame_mut()) {
                let frame = (*Ptr::to(&mut FrameCloner::new(self.graph, rt::function_ref!(map_value(_)))))
                    .clone(info.top_frame_mut());
                info.set_top_frame(frame);
                self.graph.add_eager_top_frame(frame);
            }
        }
        if node.properties().can_lazy_deopt() {
            let info = node.lazy_deopt_info_mut();
            if needs_update(info.top_frame_mut()) {
                let (old_frame, result_location, result_size) = info.get_frame_for_cloning().parts();
                let frame =
                    (*Ptr::to(&mut FrameCloner::new(self.graph, rt::function_ref!(map_value(_))))).clone(old_frame);
                info.set_top_frame(frame);
                self.graph.add_lazy_top_frame(frame, result_location, result_size);
            }
        }
    }

    pub unsafe fn rewrite_uses(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        if_true: Ptr<BranchThreaderSide>,
        if_false: Ptr<BranchThreaderSide>,
    ) {
        let range = candidate.merge.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            self.for_each_use(phi, move |node: Ptr<NodeBase>, block: Ptr<BasicBlock>| {
                let rewrite_input = move |i: i32, user_block: Ptr<BasicBlock>| {
                    let input = node.input_node_mut(i);
                    if input.is_null() || input.unwrap_identities_mut() != phi.cast() {
                        return;
                    }
                    let value = self.value_at(candidate, phi, user_block, if_true, if_false);
                    if value == phi.cast() {
                        return;
                    }
                    node.change_input(i, value);
                    self.add_use(value, node, block);
                };
                let user = node.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                if !user.is_null() {
                    let mut i: i32 = 0;
                    while i < user.input_count() {
                        'next: {
                            let predecessor = user.predecessor_at(i);
                            // The new merges aren't connected yet. Their Phis have what they
                            // need.
                            if predecessor == if_true.edge_split || predecessor == if_false.edge_split {
                                break 'next;
                            }
                            rewrite_input(i, predecessor);
                        }
                        i += 1;
                    }
                    return;
                }
                if block.is_dead() || contains_basic_block(candidate.blocks.p(), block.p()) {
                    return;
                }
                let mut i: i32 = 0;
                while i < node.input_count() {
                    rewrite_input(i, block);
                    i += 1;
                }
                self.rewrite_uses_in_frames(candidate, node, block, if_true, if_false);
            });
            self.fill_pending_phis(candidate, if_true, if_false);
            begin.inc();
        }
    }

    pub unsafe fn insert_before(&self, target: Ptr<BasicBlock>, new_blocks: Ptr<ZoneVector<Ptr<BasicBlock>>>) {
        let blocks = self.graph.blocks();
        let it = find::<_, _, *mut BasicBlock>(blocks.begin_mut(), blocks.end_mut(), target.p());
        check_ne!(it, blocks.end_mut(), c"it != blocks.end()");
        check_ne!(it, blocks.begin_mut(), c"it != blocks.begin()");
        self.graph.add_blocks_at(new_blocks, distance(blocks.begin_mut(), it).wrapping_sub(1) as usize);
    }

    pub unsafe fn rewire_control_flow(
        &self,
        candidate: Ptr<BranchThreaderCandidate>,
        if_true: Ptr<BranchThreaderSide>,
        if_false: Ptr<BranchThreaderSide>,
        has_unknown: bool,
    ) {
        let merge = candidate.merge;
        rt::object!(SmallVector<i32, 8>, known = <SmallVector<i32, 8>>::construct());
        {
            let mut t = rt::room!([Ptr<BranchThreaderSide>; 2]);
            *t.p().cast::<Ptr<BranchThreaderSide>>().m() = if_true;
            *t.p().cast::<Ptr<BranchThreaderSide>>().add(1).m() = if_false;
            let range = initializer_list::<Ptr<BranchThreaderSide>>::of(t.p().raw());
            for side in rt::values(range.begin(), range.end()) {
                let target = side.target;
                if side.new_merge.is_null() {
                    if has_unknown {
                        continue;
                    }
                    // Nothing leads to this side anymore.
                    if target.has_state() {
                        target.state().remove_predecessor_at(0);
                    } else {
                        target.set_predecessor(Ptr::null());
                    }
                    self.graph.set_may_have_unreachable_blocks(true);
                    continue;
                }
                self.new_jump(side.new_merge, target, 0);
                if target.has_state() {
                    rt::dcheck!(target.predecessor_count() == 1);
                    // DCHECK_EQ(target->predecessor_at(0), candidate.blocks.back());
                    target.state().set_predecessor_at(0, side.new_merge);
                } else {
                    // DCHECK_EQ(target->predecessor(), candidate.blocks.back());
                    target.set_predecessor(side.new_merge);
                }
                let mut i: usize = 0;
                while i < side.predecessors.size() {
                    let index = *side.predecessors.index_mut(i);
                    let jump = (*merge.predecessor_at(index).control_node()).cast_mut::<UnconditionalControlNode>();
                    rt::dcheck!(jump.target() == merge);
                    jump.set_target(side.new_merge);
                    jump.set_predecessor_id(i as i32);
                    known.push_back(index);
                    i += 1;
                }
                let mut new_blocks = ZoneVector::<Ptr<BasicBlock>>::new(self.zone());
                if !side.edge_split.is_null() {
                    if side == if_true {
                        candidate.branch.set_if_true(side.edge_split);
                    } else {
                        candidate.branch.set_if_false(side.edge_split);
                    }
                    new_blocks.push_back_copy(side.edge_split.p());
                }
                new_blocks.push_back_copy(side.new_merge.p());
                self.insert_before(target, new_blocks.p());
                self.worklist.push_back_copy(side.new_merge.p());
            }
        }
        // From the last to the first, since this moves those behind.
        sort_2(known.begin_mut(), known.end_mut());
        while !known.empty() {
            merge.state().remove_predecessor_at(*known.back_mut());
            known.pop_back(1);
        }
        if !has_unknown {
            rt::dcheck!(merge.predecessor_count() == 0);
            let blocks = self.graph.blocks();
            blocks.erase_with_last(
                remove_if_ptr(blocks.begin_mut(), blocks.end_mut(), move |block: Ptr<BasicBlock>| {
                    contains_basic_block(candidate.blocks.p(), block.p())
                }),
                blocks.end_mut(),
            );
            for block in rt::values(candidate.blocks.begin(), candidate.blocks.end()) {
                block.mark_dead();
            }
        }
    }

    pub unsafe fn try_thread(&self, candidate: Ptr<BranchThreaderCandidate>) -> bool {
        let merge = candidate.merge;
        rt::object!(if_true = BranchThreaderSide::construct());
        rt::object!(if_false = BranchThreaderSide::construct());
        if_true.m().target = candidate.branch.if_true();
        if_false.m().target = candidate.branch.if_false();
        rt::dcheck!(if_true.target != if_false.target);
        let mut has_unknown = false;
        let mut i: i32 = 0;
        while i < merge.predecessor_count() {
            let outcome = self.evaluate_at_end_of(
                merge.predecessor_at(i),
                candidate.branch,
                candidate.condition.cast(),
                candidate.condition.input_node_mut(i).unwrap_identities_mut(),
            );
            if !outcome.has_value() {
                has_unknown = true;
            } else {
                (if *outcome.deref_mut() { if_true } else { if_false }).predecessors.push_back(i);
            }
            i += 1;
        }
        if if_true.predecessors.empty() && if_false.predecessors.empty() {
            return false;
        }
        if !self.compute_definitions(candidate, if_true, if_false) {
            return false;
        }
        if !self.all_uses_are_covered(candidate) {
            if V8_FLAGS.trace_turbolev_branch_threading.to_value() && self.tracer.is_enabled() {
                rt::object!(t = TraceLogger::construct(self.tracer));
                t.shl_i8::<20>(Ptr::new(rt::literal(b"[branch-threading] \0")))
                    .shl_i8::<2>(Ptr::new(rt::literal(b"b\0")))
                    .shl(merge.id())
                    .shl_i8::<43>(Ptr::new(rt::literal(b": skip, some uses aren't behind the branch\0")));
            }
            return false;
        }
        if V8_FLAGS.trace_turbolev_branch_threading.to_value() && self.tracer.is_enabled() {
            rt::object!(t = TraceLogger::construct(self.tracer));
            t.shl_i8::<20>(Ptr::new(rt::literal(b"[branch-threading] \0")))
                .shl_i8::<2>(Ptr::new(rt::literal(b"b\0")))
                .shl(merge.id())
                .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                .shl(if_true.predecessors.size())
                .shl_i8::<6>(Ptr::new(rt::literal(b" to b\0")))
                .shl(if_true.target.id())
                .shl_i8::<3>(Ptr::new(rt::literal(b", \0")))
                .shl(if_false.predecessors.size())
                .shl_i8::<6>(Ptr::new(rt::literal(b" to b\0")))
                .shl(if_false.target.id())
                .shl_3::<Ptr<i8>, _>(if has_unknown { c", others unknown".p() } else { Ptr::new(rt::EMPTY.as_ptr()) });
        }
        let range = merge.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            raw_hash_set_2::<FlatHashSetPolicy<Ptr<ValueNode>>>::insert_0::<Ptr<Phi>, ()>(
                &self.bypassed_values,
                phi.p(),
            );
            begin.inc();
        }
        for block in rt::values(candidate.blocks.begin(), candidate.blocks.end()) {
            let range_2 = block.nodes();
            for node in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                if node.is_null() {
                    continue;
                }
                let value = node.try_cast_mut_value_node();
                if !value.is_null() {
                    raw_hash_set_2::<FlatHashSetPolicy<Ptr<ValueNode>>>::insert::<Ptr<ValueNode>, Ptr<ValueNode>, ()>(
                        &self.bypassed_values,
                        value,
                    );
                }
            }
        }
        self.create_new_merge(candidate, if_true, has_unknown);
        self.create_new_merge(candidate, if_false, has_unknown);
        self.rewrite_uses(candidate, if_true, if_false);
        RawHashSetPhi::clear::<false, 24, 16>(&self.rejoined);
        self.rewire_control_flow(candidate, if_true, if_false, has_unknown);
        if self.graph.may_have_unreachable_blocks() {
            self.graph.remove_unreachable_blocks();
        }
        true
    }

    /// What is known at the backedges of loops was recorded when the graph was
    /// built.
    pub unsafe fn remove_from_loop_facts(&self) {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if block.is_dead() || !block.is_loop() {
                continue;
            }
            if block.state().is_resumable_loop() {
                continue;
            }
            block.state().as_loop_header().backedge_known_node_aspects().remove_backedge_nodes_if(rt::function_ref!(
                move |node: Ptr<ValueNode>| raw_hash_set_2::<FlatHashSetPolicy<Ptr<ValueNode>>>::contains::<
                    Ptr<ValueNode>,
                    Ptr<ValueNode>,
                    ValueNode,
                >(&self.bypassed_values, node.p())
            ));
        }
    }

    /// Returns true if the graph has changed.
    pub unsafe fn run(&self) -> bool {
        let range = self.graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            rt::object!(candidate = BranchThreaderCandidate::construct());
            if Self::find_candidate(block, candidate) {
                self.worklist.push_back_copy(block.p());
            }
        }
        if self.worklist.empty() {
            return false;
        }
        self.collect_uses();
        let mut changed = false;
        let mut i: usize = 0;
        while i < self.worklist.size() {
            'next: {
                rt::object!(candidate = BranchThreaderCandidate::construct());
                if !Self::find_candidate(*self.worklist.index_mut(i), candidate) {
                    break 'next;
                }
                changed |= self.try_thread(candidate);
            }
            i += 1;
        }
        if changed {
            self.remove_from_loop_facts();
        }
        changed
    }
}

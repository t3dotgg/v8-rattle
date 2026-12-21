// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis-reducer.cc, src/compiler/escape-analysis-reducer.h

use std::ptr;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::set::SetNodeZoneAllocator;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::vector::vector;
use crate::src::base::logging::{check_not_null, unreachable, v8_fatal};
use crate::src::common::globals::{CreateArgumentsType, TAGGED_SIZE};
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::FrameState;
use crate::src::compiler::escape_analysis::{EscapeAnalysisResult, VirtualObject};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::skip_value_identities;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{element_access_of, field_access_of, new_arguments_elements_parameters_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeSet, NodeVector, ZoneUnorderedSet};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Perform hash-consing when creating or mutating nodes. Used to avoid duplicate
/// nodes when creating object_state, state_values and FrameState nodes
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCache {
    pub graph: Ptr<TFGraph>,
    pub cache: ZoneUnorderedSet<Ptr<Node>, NodeHashCode, NodeEquals>,
    /// Unused nodes whose memory can be recycled.
    pub temp_nodes: NodeVector,
}

impl NodeHashCache {
    #[inline]
    pub unsafe fn destroy(&self) { self.cache.destroy(); }
}

/// Handle to a conceptually new mutable node. Tries to reuse existing nodes
/// and to recycle memory if possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCacheConstructor {
    pub node_cache: Ptr<NodeHashCache>,
    /// Original node, copied on write.
    pub from: Ptr<Node>,
    /// Temporary node used for mutations, can be recycled if cache is hit.
    pub tmp: Ptr<Node>,
}

impl NodeHashCacheConstructor {
    /// Construct a new node as a clone of [from].
    #[inline]
    pub unsafe fn new(cache: Ptr<NodeHashCache>, from: Ptr<Node>) -> Self {
        Self { node_cache: cache, from, tmp: Ptr::null() }
    }

    /// Modify the new node.
    #[inline]
    pub unsafe fn replace_value_input(&self, input: Ptr<Node>, i: i32) {
        if self.tmp.is_null() && input == NodeProperties::get_value_input(self.from, i) {
            return;
        }
        let node = self.mutable_node();
        NodeProperties::replace_value_input(node, input, i);
    }

    #[inline]
    pub unsafe fn replace_input(&self, input: Ptr<Node>, i: i32) {
        if self.tmp.is_null() && input == self.from.input_at(i) {
            return;
        }
        let node = self.mutable_node();
        node.replace_input(i, input);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeEquals {
    pub _empty: u8,
}

impl NodeEquals {
    #[inline]
    pub unsafe fn call(self, a: Ptr<Node>, b: Ptr<Node>) -> bool { NodeProperties::equals(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCode {
    pub _empty: u8,
}

impl NodeHashCode {
    #[inline]
    pub unsafe fn call(self, n: Ptr<Node>) -> usize { NodeProperties::hash_code(n) }
}

impl NodeHashCache {
    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<TFGraph>, zone: Ptr<Zone>) {
        self.m().graph = graph;
        self.cache.construct(zone, 0);
        self.m().temp_nodes = NodeVector::new(zone);
    }

    #[inline]
    pub unsafe fn insert(&self, node: Ptr<Node>) { self.cache.insert_copy(node.p()); }
}

/// Modify the graph according to the information computed in the previous phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisReducer {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub analysis_result: EscapeAnalysisResult,
    pub object_id_cache: NodeVector,
    pub node_cache: NodeHashCache,
    pub arguments_elements: NodeSet,
    pub zone: Ptr<Zone>,
}

rt::derives!(EscapeAnalysisReducer, base: AdvancedReducer);

impl EscapeAnalysisReducer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.arguments_elements.destroy();
        self.node_cache.destroy();
        AdvancedReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"EscapeAnalysisReducer".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn analysis_result(&self) -> EscapeAnalysisResult { self.analysis_result }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisReducerVtable {
    pub destroy: unsafe fn(*mut EscapeAnalysisReducer),
    pub delete: unsafe fn(*mut EscapeAnalysisReducer),
    pub reducer_name: unsafe fn(*const EscapeAnalysisReducer) -> *const i8,
    pub finalize: unsafe fn(*mut EscapeAnalysisReducer),
    pub reduce: unsafe fn(*mut EscapeAnalysisReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for EscapeAnalysisReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut EscapeAnalysisReducer) { EscapeAnalysisReducer::destroy(&*this) }
}

pub static ESCAPE_ANALYSIS_REDUCER_VTABLE: rt::Const<(rt::VTable<EscapeAnalysisReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EscapeAnalysisReducerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
            finalize: |p0| unsafe { (*p0).finalize() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl EscapeAnalysisReducer {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        analysis_result: EscapeAnalysisResult,
        zone: Ptr<Zone>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(ESCAPE_ANALYSIS_REDUCER_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().analysis_result = analysis_result;
        self.m().object_id_cache = NodeVector::new(zone);
        self.node_cache.construct(jsgraph.graph(), zone);
        self.arguments_elements.construct(zone);
        self.m().zone = zone;
    }

    pub unsafe fn replace_node(&self, original: Ptr<Node>, replacement: Ptr<Node>) -> Reduction {
        let vobject = Ptr::to(&mut self.analysis_result()).get_virtual_object(replacement);
        if matches!(replacement.opcode(), IrOpcodeValue::Dead) || (!vobject.is_null() && !vobject.has_escaped()) {
            self.relax_effects_and_controls(original);
            return AdvancedReducer::replace(replacement);
        }
        let replacement_type = NodeProperties::get_type(replacement);
        let original_type = NodeProperties::get_type(original);
        if replacement_type.is(original_type) {
            self.relax_effects_and_controls(original);
            return AdvancedReducer::replace(replacement);
        }
        // We need to guard the replacement if we would widen the type otherwise.
        rt::dcheck!(1 == original.op().effect_output_count());
        rt::dcheck!(1 == original.op().effect_input_count());
        rt::dcheck!(1 == original.op().control_input_count());
        let effect = NodeProperties::get_effect_input(original, 0);
        let control = NodeProperties::get_control_input(original, 0);
        original.trim_input_count(0);
        original.append_input(self.jsgraph().zone(), replacement);
        original.append_input(self.jsgraph().zone(), effect);
        original.append_input(self.jsgraph().zone(), control);
        NodeProperties::set_type(original, Type::intersect(original_type, replacement_type, self.jsgraph().zone()));
        NodeProperties::change_op(original, self.jsgraph().common().type_guard(original_type));
        self.replace_with_value(original, original, original, control);
        Reducer::no_change()
    }

    pub unsafe fn object_id_node(&self, vobject: Ptr<VirtualObject>) -> Ptr<Node> {
        let id = vobject.id();
        if id as usize >= self.object_id_cache.size() {
            self.object_id_cache.resize_usize(id.wrapping_add(1) as usize);
        }
        if (*self.object_id_cache.index_mut(id as usize)).is_null() {
            let node = self.jsgraph().graph().new_node_2(self.jsgraph().common().object_id(id));
            NodeProperties::set_type(node, Type::object());
            *self.object_id_cache.index_mut(id as usize).m() = node;
        }
        *self.object_id_cache.index_mut(id as usize)
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        let replacement = Ptr::to(&mut self.analysis_result()).get_replacement_of(node);
        if !replacement.is_null() {
            rt::dcheck!(
                !matches!(node.opcode(), IrOpcodeValue::Allocate)
                    && !matches!(node.opcode(), IrOpcodeValue::FinishRegion)
            );
            rt::dcheck!(replacement != node);
            return self.replace_node(node, replacement);
        }
        match node.opcode() {
            IrOpcodeValue::Allocate | IrOpcodeValue::TypeGuard => {
                let vobject = Ptr::to(&mut self.analysis_result()).get_virtual_object(node);
                if !vobject.is_null() && !vobject.has_escaped() {
                    self.relax_effects_and_controls(node);
                }
                Reducer::no_change()
            }
            IrOpcodeValue::FinishRegion => {
                let effect = NodeProperties::get_effect_input(node, 0);
                if matches!(effect.opcode(), IrOpcodeValue::BeginRegion) {
                    self.relax_effects_and_controls(effect);
                    self.relax_effects_and_controls(node);
                }
                Reducer::no_change()
            }
            IrOpcodeValue::NewArgumentsElements => {
                SetNodeZoneAllocator::insert_copy(&self.arguments_elements, node.p());
                Reducer::no_change()
            }
            _ => {
                // TODO(sigurds): Change this to get_frame_state_input_count once
                // it is working. For now we use effect_input_count > 0 to determine
                // whether a node might have a frame state input.
                if node.op().effect_input_count() > 0 {
                    self.reduce_frame_state_inputs(node);
                }
                Reducer::no_change()
            }
        }
    }
}

/// While doing DFS on the FrameState tree, we have to recognize duplicate
/// occurrences of virtual objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator {
    pub zone: Ptr<Zone>,
    pub is_duplicate: BitVector,
}

impl Deduplicator {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.is_duplicate.construct();
    }

    #[inline]
    pub unsafe fn seen_before(&self, vobject: Ptr<VirtualObject>) -> bool {
        rt::dcheck!(vobject.id() <= i32::MAX as u32);
        let id = vobject.id() as i32;
        if id >= self.is_duplicate.length() {
            self.is_duplicate.resize(id.wrapping_add(1), self.zone);
        }
        let is_duplicate = self.is_duplicate.contains(id);
        self.is_duplicate.add(id);
        is_duplicate
    }
}

impl EscapeAnalysisReducer {
    pub unsafe fn reduce_frame_state_inputs(&self, node: Ptr<Node>) {
        rt::dcheck!(node.op().effect_input_count() >= 1);
        let mut i: i32 = 0;
        while i < node.input_count() {
            let input = node.input_at(i);
            if matches!(input.opcode(), IrOpcodeValue::FrameState) {
                rt::local!(deduplicator = Deduplicator::construct(self.zone()));
                let ret_ = self.reduce_deopt_state(input, node, deduplicator);
                if !ret_.is_null() {
                    node.replace_input(i, ret_);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn reduce_deopt_state(
        &self,
        node: Ptr<Node>,
        effect: Ptr<Node>,
        deduplicator: Ptr<Deduplicator>,
    ) -> Ptr<Node> {
        if matches!(node.opcode(), IrOpcodeValue::FrameState) {
            let new_node = NodeHashCacheConstructor::new(self.node_cache.p(), node);
            // This input order is important to match the DFS traversal used in the
            // instruction selector. Otherwise, the instruction selector might find a
            // duplicate node before the original one.
            {
                rt::local!(t, [i32; 6]);
                *t.cast::<i32>().m() = FrameState::FRAME_STATE_OUTER_STATE_INPUT;
                *t.cast::<i32>().add(1).m() = FrameState::FRAME_STATE_FUNCTION_INPUT;
                *t.cast::<i32>().add(2).m() = FrameState::FRAME_STATE_PARAMETERS_INPUT;
                *t.cast::<i32>().add(3).m() = FrameState::FRAME_STATE_CONTEXT_INPUT;
                *t.cast::<i32>().add(4).m() = FrameState::FRAME_STATE_LOCALS_INPUT;
                *t.cast::<i32>().add(5).m() = FrameState::FRAME_STATE_STACK_INPUT;
                let range = initializer_list::<i32>::of(t.raw());
                for input_id in rt::values(range.begin(), range.end()) {
                    let input = node.input_at(input_id);
                    new_node.replace_input(self.reduce_deopt_state(input, effect, deduplicator), input_id);
                }
            }
            new_node.get()
        } else if matches!(node.opcode(), IrOpcodeValue::StateValues) {
            let new_node = NodeHashCacheConstructor::new(self.node_cache.p(), node);
            let mut i: i32 = 0;
            while i < node.op().value_input_count() {
                let input = NodeProperties::get_value_input(node, i);
                new_node.replace_value_input(self.reduce_deopt_state(input, effect, deduplicator), i);
                i += 1;
            }
            new_node.get()
        } else {
            let vobject = Ptr::to(&mut self.analysis_result()).get_virtual_object(skip_value_identities(node));
            if !vobject.is_null() {
                if vobject.has_escaped() {
                    return node;
                }
                if deduplicator.seen_before(vobject) {
                    self.object_id_node(vobject)
                } else {
                    rt::scoped!(
                        vector<Ptr<Node>, allocator<Ptr<Node>>>,
                        inputs = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
                    );
                    let mut offset: i32 = 0;
                    while offset < vobject.size() {
                        let field =
                            Ptr::to(&mut self.analysis_result()).get_virtual_object_field(vobject, offset, effect);
                        check_not_null!(field, c"(field) != nullptr");
                        if field != self.jsgraph().dead() {
                            inputs.push_back_move(self.reduce_deopt_state(field, effect, deduplicator));
                        }
                        offset = offset.wrapping_add(TAGGED_SIZE);
                    }
                    let num_inputs = inputs.size() as i32;
                    rt::local!(
                        new_node = NodeHashCacheConstructor::construct(
                            self.node_cache.p(),
                            self.jsgraph().common().object_state(vobject.id(), num_inputs),
                            num_inputs,
                            inputs.front_mut(),
                            NodeProperties::get_type(node)
                        )
                    );
                    new_node.get()
                }
            } else {
                node
            }
        }
    }

    /// Verifies that all virtual allocation nodes have been dealt with. Run it
    /// after this reducer has been applied.
    pub unsafe fn verify_replacement(&self) {
        rt::local!(all = AllNodes::construct(self.zone(), self.jsgraph().graph(), true));
        for node in rt::values(all.reachable.begin_mut(), all.reachable.end_mut()) {
            if matches!(node.opcode(), IrOpcodeValue::Allocate) {
                let vobject = Ptr::to(&mut self.analysis_result()).get_virtual_object(node);
                if !vobject.is_null() {
                    if !vobject.has_escaped() {
                        v8_fatal(
                            c"Escape analysis failed to remove node %s#%d\n".p(),
                            rt::va!(node.op().mnemonic(), node.id()),
                        );
                    }
                }
            }
        }
    }

    pub unsafe fn finalize(&self) {
        rt::local!(op_typer = OperationTyper::construct(self.broker, self.jsgraph().graph().zone()));
        let begin = SetNodeZoneAllocator::begin_mut(&self.arguments_elements);
        let end = SetNodeZoneAllocator::end_mut(&self.arguments_elements);
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let node = *begin.deref();
                let params = new_arguments_elements_parameters_of(node.op());
                let type_ = params.arguments_type();
                let mapped_count: i32 = if matches!(type_, CreateArgumentsType::MappedArguments) {
                    params.formal_parameter_count()
                } else {
                    0
                };
                let arguments_length = NodeProperties::get_value_input(node, 0);
                if !matches!(arguments_length.opcode(), IrOpcodeValue::ArgumentsLength) {
                    break 'next;
                }
                let mut arguments_length_state: Ptr<Node> = Ptr::null();
                {
                    let range = arguments_length.use_edges();
                    let begin_2 = range.begin();
                    let end_2 = range.end();
                    while begin_2.ne(end_2) {
                        let edge = begin_2.deref();
                        let use_ = edge.from();
                        match use_.opcode() {
                            IrOpcodeValue::ObjectState
                            | IrOpcodeValue::TypedObjectState
                            | IrOpcodeValue::StateValues
                            | IrOpcodeValue::TypedStateValues => {
                                if arguments_length_state.is_null() {
                                    arguments_length_state = self
                                        .jsgraph()
                                        .graph()
                                        .new_node_2(self.jsgraph().common().arguments_length_state());
                                    NodeProperties::set_type(arguments_length_state, Type::other_internal());
                                }
                                edge.update_to(arguments_length_state);
                            }
                            _ => {}
                        }
                        begin_2.inc();
                    }
                }
                let mut escaping_use = false;
                let loads = NodeVector::new(self.zone());
                let range = node.use_edges();
                let begin_2 = range.begin();
                let end_2 = range.end();
                'outer: while begin_2.ne(end_2) {
                    'next2: {
                        let edge = begin_2.deref();
                        let use_ = edge.from();
                        if !NodeProperties::is_value_edge(edge) {
                            break 'next2;
                        }
                        if use_.use_edges().empty() {
                            // A node without uses is dead, so we don't have to care about it.
                            break 'next2;
                        }
                        match use_.opcode() {
                            IrOpcodeValue::StateValues
                            | IrOpcodeValue::TypedStateValues
                            | IrOpcodeValue::ObjectState
                            | IrOpcodeValue::TypedObjectState => {}
                            IrOpcodeValue::LoadElement => {
                                if mapped_count == 0 {
                                    loads.push_back_copy(use_.p());
                                } else {
                                    escaping_use = true;
                                }
                            }
                            IrOpcodeValue::LoadField => {
                                if field_access_of(use_.op()).offset as usize
                                    == offset_of!(FixedArray, base.base.length)
                                {
                                    loads.push_back_copy(use_.p());
                                } else {
                                    escaping_use = true;
                                }
                            }
                            _ => {
                                // If the arguments elements node node is used by an unhandled node,
                                // then we cannot remove this allocation.
                                escaping_use = true;
                            }
                        }
                        if escaping_use {
                            break 'outer;
                        }
                    }
                    begin_2.inc();
                }
                if !escaping_use {
                    let arguments_elements_state =
                        self.jsgraph().graph().new_node_2(self.jsgraph().common().arguments_elements_state(type_));
                    NodeProperties::set_type(arguments_elements_state, Type::other_internal());
                    self.replace_with_value(node, arguments_elements_state, Ptr::null(), Ptr::null());
                    for load in rt::values(loads.begin_mut(), loads.end_mut()) {
                        match load.opcode() {
                            IrOpcodeValue::LoadElement => {
                                let access = element_access_of(load.op());
                                if !access.machine_type.IsTagged() {
                                    // We could have generated (unreachable) branches where we load
                                    // non-tagged elements due to clobbered feedback.
                                    NodeProperties::remove_value_inputs(load);
                                    NodeProperties::change_op(load, self.jsgraph().common().unreachable());
                                    let dead_value = self.jsgraph().graph().new_node_with_node(
                                        self.jsgraph().common().dead_value(access.machine_type.representation(), 1),
                                        load,
                                    );
                                    NodeProperties::set_type(load, Type::none());
                                    NodeProperties::set_type(dead_value, Type::none());
                                    NodeProperties::replace_uses(load, dead_value, load, Ptr::null(), Ptr::null());
                                    NodeProperties::replace_value_input(dead_value, load, 0);
                                    continue;
                                }
                                let index = NodeProperties::get_value_input(load, 1);
                                let formal_parameter_count =
                                    self.jsgraph().constant_no_hole(params.formal_parameter_count() as f64);
                                NodeProperties::set_type(
                                    formal_parameter_count,
                                    Type::constant(
                                        params.formal_parameter_count() as f64,
                                        self.jsgraph().graph().zone(),
                                    ),
                                );
                                let offset_to_first_elem = self
                                    .jsgraph()
                                    .constant_no_hole(CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP as f64);
                                if !NodeProperties::is_typed(offset_to_first_elem) {
                                    NodeProperties::set_type(
                                        offset_to_first_elem,
                                        Type::constant(
                                            CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP as f64,
                                            self.jsgraph().graph().zone(),
                                        ),
                                    );
                                }
                                let mut offset = self.jsgraph().graph().new_node_with_2_nodes(
                                    self.jsgraph().simplified().number_add(),
                                    index,
                                    offset_to_first_elem,
                                );
                                let offset_type = op_typer.number_add(
                                    NodeProperties::get_type(index),
                                    NodeProperties::get_type(offset_to_first_elem),
                                );
                                NodeProperties::set_type(offset, offset_type);
                                if matches!(type_, CreateArgumentsType::RestParameter) {
                                    // In the case of rest parameters we should skip the formal
                                    // parameters.
                                    offset = self.jsgraph().graph().new_node_with_2_nodes(
                                        self.jsgraph().simplified().number_add(),
                                        offset,
                                        formal_parameter_count,
                                    );
                                    NodeProperties::set_type(
                                        offset,
                                        op_typer
                                            .number_add(offset_type, NodeProperties::get_type(formal_parameter_count)),
                                    );
                                }
                                let frame =
                                    self.jsgraph().graph().new_node_2(self.jsgraph().machine().load_frame_pointer());
                                NodeProperties::set_type(frame, Type::external_pointer());
                                NodeProperties::replace_value_input(load, frame, 0);
                                NodeProperties::replace_value_input(load, offset, 1);
                                NodeProperties::change_op(load, self.jsgraph().simplified().load_stack_argument());
                            }
                            IrOpcodeValue::LoadField => {
                                // DCHECK_EQ(field_access_of(load->op()).offset, offsetof(FixedArray, length));
                                let length = NodeProperties::get_value_input(node, 0);
                                self.replace_with_value(load, length, Ptr::null(), Ptr::null());
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                    }
                }
            }
            begin.inc();
        }
    }
}

impl NodeHashCache {
    pub unsafe fn query(&self, node: Ptr<Node>) -> Ptr<Node> {
        let it = self.cache.find_mut(node.p());
        if ne_hash_const_iterator(it, self.cache.end_mut()) { *it.deref() } else { Ptr::null() }
    }
}

impl NodeHashCacheConstructor {
    /// Construct a new node from scratch.
    pub unsafe fn construct(
        &self,
        cache: Ptr<NodeHashCache>,
        op: Ptr<Operator>,
        input_count: i32,
        inputs: Ptr<Ptr<Node>>,
        type_: Type,
    ) {
        self.m().node_cache = cache;
        self.m().from = Ptr::null();
        if !self.node_cache.temp_nodes.empty() {
            self.m().tmp = *self.node_cache.temp_nodes.back_mut();
            self.node_cache.temp_nodes.pop_back();
            let tmp_input_count = self.tmp.input_count();
            if input_count <= tmp_input_count {
                self.tmp.trim_input_count(input_count);
            }
            for i in 0..input_count {
                if i < tmp_input_count {
                    self.tmp.replace_input(i, *inputs.offset(i as isize));
                } else {
                    self.tmp.append_input(self.node_cache.graph.zone(), *inputs.offset(i as isize));
                }
            }
            NodeProperties::change_op(self.tmp, op);
        } else {
            self.m().tmp = self.node_cache.graph.new_node_with_input_count(op, input_count, inputs, false);
        }
        NodeProperties::set_type(self.tmp, type_);
    }

    /// Obtain the mutated node or a cached copy. Invalidates the [Constructor].
    pub unsafe fn get(&self) -> Ptr<Node> {
        rt::dcheck!(!self.tmp.is_null() || !self.from.is_null());
        let mut node: Ptr<Node>;
        if self.tmp.is_null() {
            node = self.node_cache.query(self.from);
            if node.is_null() {
                node = self.from;
            }
        } else {
            node = self.node_cache.query(self.tmp);
            if !node.is_null() {
                self.node_cache.temp_nodes.push_back_copy(self.tmp.p());
            } else {
                node = self.tmp;
                self.node_cache.insert(node);
            }
        }
        self.m().from = Ptr::null();
        self.m().tmp = Ptr::null();
        node
    }

    pub unsafe fn mutable_node(&self) -> Ptr<Node> {
        rt::dcheck!(!self.tmp.is_null() || !self.from.is_null());
        if self.tmp.is_null() {
            if self.node_cache.temp_nodes.empty() {
                self.m().tmp = self.node_cache.graph.clone_node(self.from);
            } else {
                self.m().tmp = *self.node_cache.temp_nodes.back_mut();
                self.node_cache.temp_nodes.pop_back();
                let from_input_count = self.from.input_count();
                let tmp_input_count = self.tmp.input_count();
                if from_input_count <= tmp_input_count {
                    self.tmp.trim_input_count(from_input_count);
                }
                for i in 0..from_input_count {
                    if i < tmp_input_count {
                        self.tmp.replace_input(i, self.from.input_at(i));
                    } else {
                        self.tmp.append_input(self.node_cache.graph.zone(), self.from.input_at(i));
                    }
                }
                NodeProperties::set_type(self.tmp, NodeProperties::get_type(self.from));
                NodeProperties::change_op(self.tmp, self.from.op());
            }
        }
        self.tmp
    }
}

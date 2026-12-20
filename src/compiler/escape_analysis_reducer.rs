// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/escape-analysis-reducer.cc, src/compiler/escape-analysis-reducer.h

use std::ptr;
use crate::lib::functional::LessVoid;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::set::SetNodeZoneAllocator;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::unordered_set::UnorderedSetNodeEquals;
use crate::lib::utility::__lazy_synth_three_way_comparator_2;
use crate::lib::vector::vector;
use crate::src::base::hashing;
use crate::src::base::logging::{check_not_null, unreachable, v8_fatal};
use crate::src::base::small_map::Call;
use crate::src::common::globals::{CreateArgumentsType, TAGGED_SIZE};
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState};
use crate::src::compiler::escape_analysis::{EscapeAnalysisResult, VirtualObject};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::{Edge, Node, UseEdges, UseEdgesIterator};
use crate::src::compiler::node_matchers::skip_value_identities;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    SimplifiedOperatorBuilder, element_access_of, field_access_of, new_arguments_elements_parameters_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::frame_constants::CommonFrameConstants;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeSet, NodeVector, ZoneUnorderedSet};
use rt::offset_of;

/// Perform hash-consing when creating or mutating nodes. Used to avoid duplicate
/// nodes when creating object_state, state_values and FrameState nodes
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCache {
    pub graph: *mut TFGraph,
    pub cache: ZoneUnorderedSet<*mut Node, NodeHashCode, NodeEquals>,
    /// Unused nodes whose memory can be recycled.
    pub temp_nodes: NodeVector,
}

impl NodeHashCache {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneUnorderedSet::destroy(&raw mut (*this).cache); }
}

/// Handle to a conceptually new mutable node. Tries to reuse existing nodes
/// and to recycle memory if possible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCacheConstructor {
    pub node_cache: *mut NodeHashCache,
    /// Original node, copied on write.
    pub from: *mut Node,
    /// Temporary node used for mutations, can be recycled if cache is hit.
    pub tmp: *mut Node,
}

impl NodeHashCacheConstructor {
    /// Construct a new node as a clone of [from].
    #[inline]
    pub unsafe fn new(cache: *mut NodeHashCache, from: *mut Node) -> Self {
        Self { node_cache: cache, from, tmp: ptr::null_mut() }
    }

    /// Modify the new node.
    #[inline]
    pub unsafe fn replace_value_input(this: *mut Self, input: *mut Node, i: i32) {
        if (*this).tmp.is_null() && input == NodeProperties::get_value_input((*this).from, i) {
            return;
        }
        let node = Self::mutable_node(this);
        NodeProperties::replace_value_input(node, input, i);
    }

    #[inline]
    pub unsafe fn replace_input(this: *mut Self, input: *mut Node, i: i32) {
        if (*this).tmp.is_null() && input == Node::input_at((*this).from, i) {
            return;
        }
        let node = Self::mutable_node(this);
        Node::replace_input(node, i, input);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeEquals {
    pub _empty: u8,
}

impl NodeEquals {
    #[inline]
    pub unsafe fn call(self, a: *mut Node, b: *mut Node) -> bool { NodeProperties::equals(a, b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeHashCode {
    pub _empty: u8,
}

impl NodeHashCode {
    #[inline]
    pub unsafe fn call(self, n: *mut Node) -> usize { NodeProperties::hash_code(n) }
}

impl NodeHashCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self, graph: *mut TFGraph, zone: *mut Zone) {
        (*this).graph = graph;
        ZoneUnorderedSet::construct(&raw mut (*this).cache, zone, 0);
        (*this).temp_nodes = NodeVector::new(zone);
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, node: *mut Node) {
        UnorderedSetNodeEquals::insert_copy_2(&raw mut (*this).cache.base, &raw const node);
    }
}

rt::forward!(NodeEquals as Call<*mut Node, *mut Node>: call(this: Self, a: *mut Node, b: *mut Node) -> bool = Self::call);
rt::forward!(NodeHashCode as hashing::Call<*mut Node, ()>: call(this: Self, n: *mut Node) -> usize = Self::call);

/// Modify the graph according to the information computed in the previous phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisReducer {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub analysis_result: EscapeAnalysisResult,
    pub object_id_cache: NodeVector,
    pub node_cache: NodeHashCache,
    pub arguments_elements: NodeSet,
    pub zone: *mut Zone,
}

impl EscapeAnalysisReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NodeSet::destroy(&raw mut (*this).arguments_elements);
        NodeHashCache::destroy(&raw mut (*this).node_cache);
        AdvancedReducer::destroy(this as *mut AdvancedReducer);
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"EscapeAnalysisReducer".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn analysis_result(this: *const Self) -> EscapeAnalysisResult { (*this).analysis_result }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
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
    unsafe fn destroy(this: *mut EscapeAnalysisReducer) { EscapeAnalysisReducer::destroy(this) }
}

pub static ESCAPE_ANALYSIS_REDUCER_VTABLE: rt::Const<(rt::VTable<EscapeAnalysisReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EscapeAnalysisReducerVtable {
            destroy: EscapeAnalysisReducer::destroy,
            delete: |p0| unsafe {
                EscapeAnalysisReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: EscapeAnalysisReducer::reducer_name,
            finalize: EscapeAnalysisReducer::finalize,
            reduce: EscapeAnalysisReducer::reduce,
        },
    },));

impl EscapeAnalysisReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        analysis_result: EscapeAnalysisResult,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(ESCAPE_ANALYSIS_REDUCER_VTABLE);
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).analysis_result = analysis_result;
        (*this).object_id_cache = NodeVector::new(zone);
        NodeHashCache::construct(
            &raw mut (*this).node_cache,
            MachineGraph::graph(jsgraph as *const MachineGraph),
            zone,
        );
        NodeSet::construct(&raw mut (*this).arguments_elements, zone);
        (*this).zone = zone;
    }

    pub unsafe fn replace_node(this: *mut Self, original: *mut Node, replacement: *mut Node) -> Reduction {
        let vobject = EscapeAnalysisResult::get_virtual_object(&mut Self::analysis_result(this), replacement);
        if matches!(Node::opcode(replacement), IrOpcodeValue::Dead)
            || (!vobject.is_null() && !VirtualObject::has_escaped(vobject))
        {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, original);
            return AdvancedReducer::replace(replacement);
        }
        let replacement_type = NodeProperties::get_type(replacement);
        let original_type = NodeProperties::get_type(original);
        if Type::is(&raw const replacement_type, original_type) {
            AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, original);
            return AdvancedReducer::replace(replacement);
        }
        // We need to guard the replacement if we would widen the type otherwise.
        rt::dcheck!(1 == Operator::effect_output_count(Node::op(original)));
        rt::dcheck!(1 == Operator::effect_input_count(Node::op(original)));
        rt::dcheck!(1 == Operator::control_input_count(Node::op(original)));
        let effect = NodeProperties::get_effect_input(original, 0);
        let control = NodeProperties::get_control_input(original, 0);
        Node::trim_input_count(original, 0);
        Node::append_input(original, MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph), replacement);
        Node::append_input(original, MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph), effect);
        Node::append_input(original, MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph), control);
        NodeProperties::set_type(
            original,
            Type::intersect(
                original_type,
                replacement_type,
                MachineGraph::zone(Self::jsgraph(this) as *const MachineGraph),
            ),
        );
        NodeProperties::change_op(
            original,
            CommonOperatorBuilder::type_guard(
                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                original_type,
            ),
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, original, original, original, control);
        Reducer::no_change()
    }

    pub unsafe fn object_id_node(this: *mut Self, vobject: *const VirtualObject) -> *mut Node {
        let id = VirtualObject::id(vobject);
        if id as usize >= NodeVector::size(&raw const (*this).object_id_cache) {
            NodeVector::resize_usize(&raw mut (*this).object_id_cache, id.wrapping_add(1) as usize);
        }
        if (*NodeVector::index_mut(&raw mut (*this).object_id_cache, id as usize)).is_null() {
            let node = TFGraph::new_node_2(
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                CommonOperatorBuilder::object_id(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph), id),
            );
            NodeProperties::set_type(node, Type::object());
            *NodeVector::index_mut(&raw mut (*this).object_id_cache, id as usize) = node;
        }
        *NodeVector::index_mut(&raw mut (*this).object_id_cache, id as usize)
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let replacement = EscapeAnalysisResult::get_replacement_of(&mut Self::analysis_result(this), node);
        if !replacement.is_null() {
            rt::dcheck!(
                !matches!(Node::opcode(node), IrOpcodeValue::Allocate)
                    && !matches!(Node::opcode(node), IrOpcodeValue::FinishRegion)
            );
            rt::dcheck!(replacement != node);
            return Self::replace_node(this, node, replacement);
        }
        match Node::opcode(node) {
            IrOpcodeValue::Allocate | IrOpcodeValue::TypeGuard => {
                let vobject = EscapeAnalysisResult::get_virtual_object(&mut Self::analysis_result(this), node);
                if !vobject.is_null() && !VirtualObject::has_escaped(vobject) {
                    AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
                }
                Reducer::no_change()
            }
            IrOpcodeValue::FinishRegion => {
                let effect = NodeProperties::get_effect_input(node, 0);
                if matches!(Node::opcode(effect), IrOpcodeValue::BeginRegion) {
                    AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, effect);
                    AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
                }
                Reducer::no_change()
            }
            IrOpcodeValue::NewArgumentsElements => {
                SetNodeZoneAllocator::insert_copy::<
                    __tree_node<*mut Node, *mut Node>,
                    LessVoid,
                    __lazy_synth_three_way_comparator_2<LessVoid, *mut Node>,
                    LessVoid,
                >(&raw mut (*this).arguments_elements.base, &raw const node);
                Reducer::no_change()
            }
            _ => {
                // TODO(sigurds): Change this to get_frame_state_input_count once
                // it is working. For now we use effect_input_count > 0 to determine
                // whether a node might have a frame state input.
                if Operator::effect_input_count(Node::op(node)) > 0 {
                    Self::reduce_frame_state_inputs(this, node);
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
    pub zone: *mut Zone,
    pub is_duplicate: BitVector,
}

impl Deduplicator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        BitVector::construct(&raw mut (*this).is_duplicate);
    }

    #[inline]
    pub unsafe fn seen_before(this: *mut Self, vobject: *const VirtualObject) -> bool {
        rt::dcheck!(VirtualObject::id(vobject) <= i32::MAX as u32);
        let id = VirtualObject::id(vobject) as i32;
        if id >= BitVector::length(&raw const (*this).is_duplicate) {
            BitVector::resize(&raw mut (*this).is_duplicate, id.wrapping_add(1), (*this).zone);
        }
        let is_duplicate = BitVector::contains(&raw const (*this).is_duplicate, id);
        BitVector::add(&raw mut (*this).is_duplicate, id);
        is_duplicate
    }
}

impl EscapeAnalysisReducer {
    pub unsafe fn reduce_frame_state_inputs(this: *mut Self, node: *mut Node) {
        rt::dcheck!(Operator::effect_input_count(Node::op(node)) >= 1);
        let mut i: i32 = 0;
        while i < Node::input_count(node) {
            let input = Node::input_at(node, i);
            if matches!(Node::opcode(input), IrOpcodeValue::FrameState) {
                rt::local!(deduplicator = Deduplicator::construct(Self::zone(this)));
                let ret_ = Self::reduce_deopt_state(this, input, node, deduplicator);
                if !ret_.is_null() {
                    Node::replace_input(node, i, ret_);
                }
            }
            i += 1;
        }
    }

    pub unsafe fn reduce_deopt_state(
        this: *mut Self,
        node: *mut Node,
        effect: *mut Node,
        deduplicator: *mut Deduplicator,
    ) -> *mut Node {
        if matches!(Node::opcode(node), IrOpcodeValue::FrameState) {
            let mut new_node = NodeHashCacheConstructor::new(&raw mut (*this).node_cache, node);
            // This input order is important to match the DFS traversal used in the
            // instruction selector. Otherwise, the instruction selector might find a
            // duplicate node before the original one.
            {
                rt::local!(t, [i32; 6]);
                *(t as *mut i32) = FrameState::FRAME_STATE_OUTER_STATE_INPUT;
                *(t as *mut i32).add(1) = FrameState::FRAME_STATE_FUNCTION_INPUT;
                *(t as *mut i32).add(2) = FrameState::FRAME_STATE_PARAMETERS_INPUT;
                *(t as *mut i32).add(3) = FrameState::FRAME_STATE_CONTEXT_INPUT;
                *(t as *mut i32).add(4) = FrameState::FRAME_STATE_LOCALS_INPUT;
                *(t as *mut i32).add(5) = FrameState::FRAME_STATE_STACK_INPUT;
                let range = initializer_list::<i32>::of(t);
                for input_id in rt::values(range.begin(), range.end()) {
                    let input = Node::input_at(node, input_id);
                    NodeHashCacheConstructor::replace_input(
                        &raw mut new_node,
                        Self::reduce_deopt_state(this, input, effect, deduplicator),
                        input_id,
                    );
                }
            }
            NodeHashCacheConstructor::get(&raw mut new_node)
        } else if matches!(Node::opcode(node), IrOpcodeValue::StateValues) {
            let mut new_node = NodeHashCacheConstructor::new(&raw mut (*this).node_cache, node);
            let mut i: i32 = 0;
            while i < Operator::value_input_count(Node::op(node)) {
                let input = NodeProperties::get_value_input(node, i);
                NodeHashCacheConstructor::replace_value_input(
                    &raw mut new_node,
                    Self::reduce_deopt_state(this, input, effect, deduplicator),
                    i,
                );
                i += 1;
            }
            NodeHashCacheConstructor::get(&raw mut new_node)
        } else {
            let vobject =
                EscapeAnalysisResult::get_virtual_object(&mut Self::analysis_result(this), skip_value_identities(node));
            if !vobject.is_null() {
                if VirtualObject::has_escaped(vobject) {
                    return node;
                }
                if Deduplicator::seen_before(deduplicator, vobject) {
                    Self::object_id_node(this, vobject)
                } else {
                    rt::scoped!(
                        vector<*mut Node, allocator<*mut Node>>,
                        inputs = vector::<*mut Node, allocator<*mut Node>>::new()
                    );
                    let mut offset: i32 = 0;
                    while offset < VirtualObject::size(vobject) {
                        let field = EscapeAnalysisResult::get_virtual_object_field(
                            &mut Self::analysis_result(this),
                            vobject,
                            offset,
                            effect,
                        );
                        check_not_null!(field, c"(field) != nullptr");
                        if field != MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph) {
                            vector::push_back(
                                &raw mut inputs,
                                Self::reduce_deopt_state(this, field, effect, deduplicator),
                            );
                        }
                        offset = offset.wrapping_add(TAGGED_SIZE);
                    }
                    let num_inputs = vector::size(&raw const inputs) as i32;
                    rt::local!(
                        new_node = NodeHashCacheConstructor::construct(
                            &raw mut (*this).node_cache,
                            CommonOperatorBuilder::object_state(
                                MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                VirtualObject::id(vobject),
                                num_inputs
                            ),
                            num_inputs,
                            vector::front_mut(&raw mut inputs),
                            NodeProperties::get_type(node)
                        )
                    );
                    NodeHashCacheConstructor::get(new_node)
                }
            } else {
                node
            }
        }
    }

    /// Verifies that all virtual allocation nodes have been dealt with. Run it
    /// after this reducer has been applied.
    pub unsafe fn verify_replacement(this: *const Self) {
        rt::local!(
            all = AllNodes::construct(
                Self::zone(this),
                MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                true
            )
        );
        for node in
            rt::values(NodeVector::begin_mut(&raw mut (*all).reachable), NodeVector::end_mut(&raw mut (*all).reachable))
        {
            if matches!(Node::opcode(node), IrOpcodeValue::Allocate) {
                let vobject = EscapeAnalysisResult::get_virtual_object(&mut Self::analysis_result(this), node);
                if !vobject.is_null() {
                    if !VirtualObject::has_escaped(vobject) {
                        v8_fatal(
                            c"Escape analysis failed to remove node %s#%d\n".as_ptr(),
                            rt::va!(Operator::mnemonic(Node::op(node)), Node::id(node)),
                        );
                    }
                }
            }
        }
    }

    pub unsafe fn finalize(this: *mut Self) {
        rt::local!(
            op_typer = OperationTyper::construct(
                (*this).broker,
                TFGraph::zone(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph))
            )
        );
        let mut begin = SetNodeZoneAllocator::begin_mut(&raw mut (*this).arguments_elements.base);
        let end = SetNodeZoneAllocator::end_mut(&raw mut (*this).arguments_elements.base);
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let node = *__tree_const_iterator::deref::<*mut Node>(&raw const begin);
                let params = new_arguments_elements_parameters_of(Node::op(node));
                let type_ = (*params).arguments_type();
                let mapped_count: i32 = if matches!(type_, CreateArgumentsType::MappedArguments) {
                    (*params).formal_parameter_count()
                } else {
                    0
                };
                let arguments_length = NodeProperties::get_value_input(node, 0);
                if !matches!(Node::opcode(arguments_length), IrOpcodeValue::ArgumentsLength) {
                    break 'next;
                }
                let mut arguments_length_state: *mut Node = ptr::null_mut();
                {
                    let range = Node::use_edges(arguments_length);
                    let mut begin_2 = range.begin();
                    let end_2 = range.end();
                    while begin_2.ne(end_2) {
                        let mut edge = begin_2.deref();
                        let use_ = edge.from();
                        match Node::opcode(use_) {
                            IrOpcodeValue::ObjectState
                            | IrOpcodeValue::TypedObjectState
                            | IrOpcodeValue::StateValues
                            | IrOpcodeValue::TypedStateValues => {
                                if arguments_length_state.is_null() {
                                    arguments_length_state = TFGraph::new_node_2(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        CommonOperatorBuilder::arguments_length_state(MachineGraph::common(
                                            Self::jsgraph(this) as *const MachineGraph,
                                        )),
                                    );
                                    NodeProperties::set_type(arguments_length_state, Type::other_internal());
                                }
                                Edge::update_to(&raw mut edge, arguments_length_state);
                            }
                            _ => {}
                        }
                        UseEdgesIterator::inc(&raw mut begin_2);
                    }
                }
                let mut escaping_use = false;
                let mut loads = NodeVector::new(Self::zone(this));
                let range = Node::use_edges(node);
                let mut begin_2 = range.begin();
                let end_2 = range.end();
                'outer: while begin_2.ne(end_2) {
                    'next2: {
                        let mut edge = begin_2.deref();
                        let use_ = edge.from();
                        if !NodeProperties::is_value_edge(edge) {
                            break 'next2;
                        }
                        if UseEdges::empty(&Node::use_edges(use_)) {
                            // A node without uses is dead, so we don't have to care about it.
                            break 'next2;
                        }
                        match Node::opcode(use_) {
                            IrOpcodeValue::StateValues
                            | IrOpcodeValue::TypedStateValues
                            | IrOpcodeValue::ObjectState
                            | IrOpcodeValue::TypedObjectState => {}
                            IrOpcodeValue::LoadElement => {
                                if mapped_count == 0 {
                                    NodeVector::push_back_copy(&raw mut loads, &raw const use_);
                                } else {
                                    escaping_use = true;
                                }
                            }
                            IrOpcodeValue::LoadField => {
                                if (*field_access_of(Node::op(use_))).offset as usize
                                    == offset_of!(FixedArray, base.base.length)
                                {
                                    NodeVector::push_back_copy(&raw mut loads, &raw const use_);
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
                    UseEdgesIterator::inc(&raw mut begin_2);
                }
                if !escaping_use {
                    let arguments_elements_state = TFGraph::new_node_2(
                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                        CommonOperatorBuilder::arguments_elements_state(
                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                            type_,
                        ),
                    );
                    NodeProperties::set_type(arguments_elements_state, Type::other_internal());
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        arguments_elements_state,
                        ptr::null_mut(),
                        ptr::null_mut(),
                    );
                    for load in rt::values(NodeVector::begin_mut(&raw mut loads), NodeVector::end_mut(&raw mut loads)) {
                        match Node::opcode(load) {
                            IrOpcodeValue::LoadElement => {
                                let access = element_access_of(Node::op(load));
                                if !(*access).machine_type.IsTagged() {
                                    // We could have generated (unreachable) branches where we load
                                    // non-tagged elements due to clobbered feedback.
                                    NodeProperties::remove_value_inputs(load);
                                    NodeProperties::change_op(
                                        load,
                                        CommonOperatorBuilder::unreachable(MachineGraph::common(
                                            Self::jsgraph(this) as *const MachineGraph
                                        )),
                                    );
                                    let dead_value = TFGraph::new_node_with_node(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        CommonOperatorBuilder::dead_value(
                                            MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                                            (*access).machine_type.representation(),
                                            1,
                                        ),
                                        load,
                                    );
                                    NodeProperties::set_type(load, Type::none());
                                    NodeProperties::set_type(dead_value, Type::none());
                                    NodeProperties::replace_uses(
                                        load,
                                        dead_value,
                                        load,
                                        ptr::null_mut(),
                                        ptr::null_mut(),
                                    );
                                    NodeProperties::replace_value_input(dead_value, load, 0);
                                    continue;
                                }
                                let index = NodeProperties::get_value_input(load, 1);
                                let formal_parameter_count = JSGraph::constant_no_hole(
                                    Self::jsgraph(this),
                                    (*params).formal_parameter_count() as f64,
                                );
                                NodeProperties::set_type(
                                    formal_parameter_count,
                                    Type::constant(
                                        (*params).formal_parameter_count() as f64,
                                        TFGraph::zone(MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)),
                                    ),
                                );
                                let offset_to_first_elem = JSGraph::constant_no_hole(
                                    Self::jsgraph(this),
                                    CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP as f64,
                                );
                                if !NodeProperties::is_typed(offset_to_first_elem) {
                                    NodeProperties::set_type(
                                        offset_to_first_elem,
                                        Type::constant(
                                            CommonFrameConstants::FIXED_SLOT_COUNT_ABOVE_FP as f64,
                                            TFGraph::zone(MachineGraph::graph(
                                                Self::jsgraph(this) as *const MachineGraph
                                            )),
                                        ),
                                    );
                                }
                                let mut offset = TFGraph::new_node_with_2_nodes(
                                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                    SimplifiedOperatorBuilder::number_add(JSGraph::simplified(Self::jsgraph(this))),
                                    index,
                                    offset_to_first_elem,
                                );
                                let offset_type = OperationTyper::number_add(
                                    op_typer,
                                    NodeProperties::get_type(index),
                                    NodeProperties::get_type(offset_to_first_elem),
                                );
                                NodeProperties::set_type(offset, offset_type);
                                if matches!(type_, CreateArgumentsType::RestParameter) {
                                    // In the case of rest parameters we should skip the formal
                                    // parameters.
                                    offset = TFGraph::new_node_with_2_nodes(
                                        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                        SimplifiedOperatorBuilder::number_add(JSGraph::simplified(Self::jsgraph(this))),
                                        offset,
                                        formal_parameter_count,
                                    );
                                    NodeProperties::set_type(
                                        offset,
                                        OperationTyper::number_add(
                                            op_typer,
                                            offset_type,
                                            NodeProperties::get_type(formal_parameter_count),
                                        ),
                                    );
                                }
                                let frame = TFGraph::new_node_2(
                                    MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                                    MachineOperatorBuilder::load_frame_pointer(MachineGraph::machine(
                                        Self::jsgraph(this) as *const MachineGraph,
                                    )),
                                );
                                NodeProperties::set_type(frame, Type::external_pointer());
                                NodeProperties::replace_value_input(load, frame, 0);
                                NodeProperties::replace_value_input(load, offset, 1);
                                NodeProperties::change_op(
                                    load,
                                    SimplifiedOperatorBuilder::load_stack_argument(JSGraph::simplified(Self::jsgraph(
                                        this,
                                    ))),
                                );
                            }
                            IrOpcodeValue::LoadField => {
                                // DCHECK_EQ(field_access_of(load->op()).offset, offsetof(FixedArray, length));
                                let length = NodeProperties::get_value_input(node, 0);
                                AdvancedReducer::replace_with_value(
                                    this as *mut AdvancedReducer,
                                    load,
                                    length,
                                    ptr::null_mut(),
                                    ptr::null_mut(),
                                );
                            }
                            _ => {
                                unreachable!();
                            }
                        }
                    }
                }
            }
            __tree_const_iterator::inc(&raw mut begin);
        }
    }
}

impl NodeHashCache {
    pub unsafe fn query(this: *mut Self, node: *mut Node) -> *mut Node {
        let it = UnorderedSetNodeEquals::find_mut(&raw mut (*this).cache.base, &raw const node);
        if ne_hash_const_iterator(it, UnorderedSetNodeEquals::end_mut(&raw mut (*this).cache.base)) {
            *it.deref()
        } else {
            ptr::null_mut()
        }
    }
}

impl NodeHashCacheConstructor {
    /// Construct a new node from scratch.
    pub unsafe fn construct(
        this: *mut Self,
        cache: *mut NodeHashCache,
        op: *const Operator,
        input_count: i32,
        inputs: *mut *mut Node,
        type_: Type,
    ) {
        (*this).node_cache = cache;
        (*this).from = ptr::null_mut();
        if !NodeVector::empty(&raw const (*(*this).node_cache).temp_nodes) {
            (*this).tmp = *NodeVector::back_mut(&raw mut (*(*this).node_cache).temp_nodes);
            NodeVector::pop_back(&raw mut (*(*this).node_cache).temp_nodes);
            let tmp_input_count = Node::input_count((*this).tmp);
            if input_count <= tmp_input_count {
                Node::trim_input_count((*this).tmp, input_count);
            }
            for i in 0..input_count {
                if i < tmp_input_count {
                    Node::replace_input((*this).tmp, i, *inputs.offset(i as isize));
                } else {
                    Node::append_input(
                        (*this).tmp,
                        TFGraph::zone((*(*this).node_cache).graph),
                        *inputs.offset(i as isize),
                    );
                }
            }
            NodeProperties::change_op((*this).tmp, op);
        } else {
            (*this).tmp =
                TFGraph::new_node_with_input_count((*(*this).node_cache).graph, op, input_count, inputs, false);
        }
        NodeProperties::set_type((*this).tmp, type_);
    }

    /// Obtain the mutated node or a cached copy. Invalidates the [Constructor].
    pub unsafe fn get(this: *mut Self) -> *mut Node {
        rt::dcheck!(!(*this).tmp.is_null() || !(*this).from.is_null());
        let mut node: *mut Node;
        if (*this).tmp.is_null() {
            node = NodeHashCache::query((*this).node_cache, (*this).from);
            if node.is_null() {
                node = (*this).from;
            }
        } else {
            node = NodeHashCache::query((*this).node_cache, (*this).tmp);
            if !node.is_null() {
                NodeVector::push_back_copy(&raw mut (*(*this).node_cache).temp_nodes, &raw const (*this).tmp);
            } else {
                node = (*this).tmp;
                NodeHashCache::insert((*this).node_cache, node);
            }
        }
        (*this).from = ptr::null_mut();
        (*this).tmp = ptr::null_mut();
        node
    }

    pub unsafe fn mutable_node(this: *mut Self) -> *mut Node {
        rt::dcheck!(!(*this).tmp.is_null() || !(*this).from.is_null());
        if (*this).tmp.is_null() {
            if NodeVector::empty(&raw const (*(*this).node_cache).temp_nodes) {
                (*this).tmp = TFGraph::clone_node((*(*this).node_cache).graph, (*this).from);
            } else {
                (*this).tmp = *NodeVector::back_mut(&raw mut (*(*this).node_cache).temp_nodes);
                NodeVector::pop_back(&raw mut (*(*this).node_cache).temp_nodes);
                let from_input_count = Node::input_count((*this).from);
                let tmp_input_count = Node::input_count((*this).tmp);
                if from_input_count <= tmp_input_count {
                    Node::trim_input_count((*this).tmp, from_input_count);
                }
                for i in 0..from_input_count {
                    if i < tmp_input_count {
                        Node::replace_input((*this).tmp, i, Node::input_at((*this).from, i));
                    } else {
                        Node::append_input(
                            (*this).tmp,
                            TFGraph::zone((*(*this).node_cache).graph),
                            Node::input_at((*this).from, i),
                        );
                    }
                }
                NodeProperties::set_type((*this).tmp, NodeProperties::get_type((*this).from));
                NodeProperties::change_op((*this).tmp, Node::op((*this).from));
            }
        }
        (*this).tmp
    }
}

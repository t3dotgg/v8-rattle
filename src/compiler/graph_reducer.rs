// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-reducer.cc, src/compiler/graph-reducer.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_Node_0, op_shl_i8_array_ref, op_shl_i8_ptr_ref,
};
use crate::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::lib::stack::__Cr_stack_NodeState_ZoneDeque_NodeState_f428c;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::node::{Edge, Node, Node_UseEdges_iterator, Node_Uses, Node_Uses_const_iterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue, ZoneStack, ZoneVector};

pub type GraphReducer_State = u8;
pub mod graph_reducer_state {
    pub const kUnvisited: u8 = 0;
    pub const kRevisit: u8 = 1;
    pub const kOnStack: u8 = 2;
    pub const kVisited: u8 = 3;
}

impl Reducer {
    /// Invoked by the {GraphReducer} when all nodes are done.  Can be used to
    /// do additional reductions at the end, which in turn can cause a new round
    /// of reductions.
    pub unsafe fn Finalize(this: *mut Self) {}

    /// Try to reduce a node if possible.
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node, observe_node_manager: *mut ObserveNodeManager) -> Reduction {
        let reduction: Reduction = ((**(this as *const *const Reducer_vtable)).Reduce)(this, node);
        if !observe_node_manager.is_null() && reduction.Changed() {
            ObserveNodeManager::OnNodeChanged(
                observe_node_manager,
                ((**(this as *const *const Reducer_vtable)).reducer_name)(this),
                node,
                reduction.replacement(),
            );
        }
        reduction
    }
}

impl GraphReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        graph: *mut TFGraph,
        tick_counter: *mut TickCounter,
        broker: *mut JSHeapBroker,
        dead: *mut Node,
        observe_node_manager: *mut ObserveNodeManager,
    ) {
        *(this as *mut AdvancedReducer_Editor) = AdvancedReducer_Editor::new();
        (*this).base.vptr = &raw const GraphReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).graph_ = graph;
        (*this).dead_ = dead;
        NodeMarker::<u8>::ctor(&raw mut (*this).state_, graph, 4);
        (*this).reducers_ = ZoneVector::<*mut Reducer>::new(zone);
        (*this).revisit_ = ZoneQueue::<*mut Node>::new(zone);
        (*this).stack_ = ZoneStack::<GraphReducer_NodeState>::new(zone);
        (*this).tick_counter_ = tick_counter;
        (*this).broker_ = broker;
        (*this).observe_node_manager_ = observe_node_manager;
        if !dead.is_null() {
            NodeProperties::SetType((*this).dead_, Type::None_());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GraphReducer_VTABLE.0.0.slots as *const rt::Table;
        ZoneStack::<GraphReducer_NodeState>::dtor::<32, 32>(&raw mut (*this).stack_);
        ZoneQueue::<*mut Node>::dtor::<64, 64>(&raw mut (*this).revisit_);
        AdvancedReducer_Editor::dtor(this as *mut AdvancedReducer_Editor);
    }

    pub unsafe fn AddReducer(this: *mut Self, reducer: *mut Reducer) {
        ZoneVector::<*mut Reducer>::internal_push_back_T_8c5cf(&raw mut (*this).reducers_, &raw const reducer);
    }

    /// Reduce a single node.
    pub unsafe fn ReduceNode(this: *mut Self, mut node: *mut Node) {
        Self::Push(this, node);
        loop {
            if !__Cr_stack_NodeState_ZoneDeque_NodeState_f428c::__Cr_empty_const_c3bf3(&raw const (*this).stack_.base) {
                // Process the node on the top of the stack, potentially pushing more or
                // popping the node off the stack.
                Self::ReduceTop(this);
            } else if !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).revisit_.base) {
                // If the stack becomes empty, revisit any nodes in the revisit queue.
                node = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut (*this).revisit_.base);
                queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut (*this).revisit_.base);
                if NodeMarker::<u8>::compiler_Get_Node_ptr_55569(&raw mut (*this).state_, node)
                    == graph_reducer_state::kRevisit
                {
                    // state can change while in queue.
                    Self::Push(this, node);
                }
            } else {
                // Run all finalizers.
                for reducer in rt::values(
                    ZoneVector::<*mut Reducer>::begin(&raw mut (*this).reducers_),
                    ZoneVector::<*mut Reducer>::end(&raw mut (*this).reducers_),
                ) {
                    ((**(reducer as *const *const Reducer_vtable)).Finalize)(reducer);
                }
                // Check if we have new nodes to revisit.
                if queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).revisit_.base) {
                    break;
                }
            }
        }
    }

    /// Reduce the whole graph.
    pub unsafe fn ReduceGraph(this: *mut Self) { Self::ReduceNode(this, TFGraph::end(Self::graph(this))); }

    /// Reduce a single node. Sets {*max_id} to the max node id before the last
    /// reducer step so that only nodes created by a replacing reducer exceed it.
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node, max_id: *mut u32) -> Reduction {
        let mut skip = ZoneVector::<*mut Reducer>::end(&raw mut (*this).reducers_);
        let mut i = ZoneVector::<*mut Reducer>::begin(&raw mut (*this).reducers_);
        while i != ZoneVector::<*mut Reducer>::end(&raw mut (*this).reducers_) {
            if i != skip {
                TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
                *max_id = TFGraph::NodeCount(Self::graph(this)).wrapping_sub(1) as u32;
                let reduction = Reducer::Reduce(*i, node, (*this).observe_node_manager_);
                if !reduction.Changed() {
                    // No change from this reducer.
                } else if reduction.replacement() == node {
                    // {replacement} == {node} represents an in-place reduction. Rerun
                    // all the other reducers for this node, as now there may be more
                    // opportunities for reduction.
                    if (*v8_flags.p()).trace_turbo_reduction.to_bool() {
                        rt::local!(unparked, UnparkedScopeIfNeeded);
                        UnparkedScopeIfNeeded::ctor(unparked, (*this).broker_, true);
                        let _unparked = rt::guard(unparked);
                        // TODO(neis): Disallow racy handle dereference once we stop
                        // supporting --no-local-heaps --no-concurrent-inlining.
                        {
                            rt::temp!(t_1, StdoutStream);
                            StdoutStream::ctor(t_1.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_i8_ptr_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                        op_shl_StdoutStream_Node_0(
                                            op_shl_i8_array_ref::<StdoutStream, 23>(
                                                t_1.live(),
                                                c"- In-place update of #".as_ptr() as *const [i8; 23],
                                            ),
                                            node,
                                        ),
                                        c" by reducer ".as_ptr() as *const [i8; 13],
                                    ),
                                    ((**(*i as *const *const Reducer_vtable)).reducer_name)(*i),
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    skip = i;
                    i = ZoneVector::<*mut Reducer>::begin(&raw mut (*this).reducers_);
                    continue;
                } else {
                    // {node} was replaced by another node.
                    if (*v8_flags.p()).trace_turbo_reduction.to_bool() {
                        rt::local!(unparked, UnparkedScopeIfNeeded);
                        UnparkedScopeIfNeeded::ctor(unparked, (*this).broker_, true);
                        let _unparked_2 = rt::guard(unparked);
                        // TODO(neis): Disallow racy handle dereference once we stop
                        // supporting --no-local-heaps --no-concurrent-inlining.
                        {
                            rt::temp!(t_2, StdoutStream);
                            StdoutStream::ctor(t_2.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_i8_ptr_ref::<StdoutStream>(
                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                        op_shl_StdoutStream_Node_0(
                                            op_shl_i8_array_ref::<StdoutStream, 8>(
                                                op_shl_StdoutStream_Node_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 19>(
                                                        t_2.live(),
                                                        c"- Replacement of #".as_ptr() as *const [i8; 19],
                                                    ),
                                                    node,
                                                ),
                                                c" with #".as_ptr() as *const [i8; 8],
                                            ),
                                            reduction.replacement(),
                                        ),
                                        c" by reducer ".as_ptr() as *const [i8; 13],
                                    ),
                                    ((**(*i as *const *const Reducer_vtable)).reducer_name)(*i),
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    return reduction;
                }
            }
            i = i.add(1);
        }
        if skip == ZoneVector::<*mut Reducer>::end(&raw mut (*this).reducers_) {
            // No change from any reducer.
            return Reducer::NoChange();
        }
        // At least one reducer did some in-place reduction.
        Reducer::Changed(node)
    }

    /// Reduce the node on top of the stack.
    pub unsafe fn ReduceTop(this: *mut Self) {
        let entry = __Cr_stack_NodeState_ZoneDeque_NodeState_f428c::__Cr_top_ce181::<32>(&raw mut (*this).stack_.base);
        let node = (*entry).node;
        if Node::IsDead(node) {
            // Node was killed while on stack.
            Self::Pop(this);
            return;
        }
        let mut node_inputs = Node::inputs(node);
        // Recurse on an input if necessary.
        let start: i32 = if (*entry).input_index < node_inputs.count() { (*entry).input_index } else { 0 };
        for i in start..node_inputs.count() {
            let input = node_inputs.op_index(i);
            if input != node && Self::Recurse(this, input) {
                (*entry).input_index = i.wrapping_add(1);
                return;
            }
        }
        for i in 0..start {
            let input = node_inputs.op_index(i);
            if input != node && Self::Recurse(this, input) {
                (*entry).input_index = i.wrapping_add(1);
                return;
            }
        }
        // Remember the max node id before reduction.
        let initial_max_id = TFGraph::NodeCount(Self::graph(this)).wrapping_sub(1) as u32;
        let mut max_id = initial_max_id;
        // All inputs should be visited or on stack. Apply reductions to node.
        let reduction = Self::Reduce(this, node, &raw mut max_id);
        // If there was no reduction, pop {node} and continue.
        if !reduction.Changed() {
            Self::Pop(this);
            return;
        }
        // Check if the reduction is an in-place update of the {node}.
        let replacement = reduction.replacement();
        if replacement == node {
            let range_1 = Node::uses(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let user = begin_1.op_deref();
                Self::Revisit(this, user);
                Node_Uses_const_iterator::op_inc(&raw mut begin_1);
            }
            // In-place update of {node}, may need to recurse on an input.
            node_inputs = Node::inputs(node);
            for i in 0..node_inputs.count() {
                let input = node_inputs.op_index(i);
                if input != node && Self::Recurse(this, input) {
                    (*entry).input_index = i.wrapping_add(1);
                    return;
                }
            }
        }
        // After reducing the node, pop it off the stack.
        Self::Pop(this);
        // Check if we have a new replacement.
        if replacement != node {
            Self::Replace_u32(this, node, replacement, max_id);
            if Node::id(replacement) > initial_max_id && Node::id(replacement) <= max_id {
                // {replacement} was created by an earlier reducer in this Reduce() step,
                // so it has not been reduced yet.
                Self::Recurse(this, replacement);
            }
        }
    }

    /// Replace {node} with {replacement}.
    pub unsafe fn Replace(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        Self::Replace_u32(this, node, replacement, u32::MAX);
    }

    /// Replace all uses of {node} with {replacement} if the id of {replacement} is
    /// less than or equal to {max_id}. Otherwise, replace all uses of {node} whose
    /// id is less than or equal to {max_id} with the {replacement}.
    pub unsafe fn Replace_u32(this: *mut Self, node: *mut Node, replacement: *mut Node, max_id: u32) {
        if node == TFGraph::start(Self::graph(this)) {
            TFGraph::SetStart(Self::graph(this), replacement);
        }
        if node == TFGraph::end(Self::graph(this)) {
            TFGraph::SetEnd(Self::graph(this), replacement);
        }
        if Node::id(replacement) <= max_id {
            // {replacement} is an old node, so unlink {node} and assume that
            // {replacement} was already reduced and finish.
            let range_1 = Node::use_edges(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let mut edge = begin_1.op_deref();
                let user = edge.from();
                Edge::UpdateTo(&raw mut edge, replacement);
                // Don't revisit this node if it refers to itself.
                if user != node {
                    Self::Revisit(this, user);
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_1);
            }
            Node::Kill(node);
        } else {
            // Replace all old uses of {node} with {replacement}, but allow new nodes
            // created by this reduction to use {node}.
            let range_2 = Node::use_edges(node);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.op_ne(end_2) {
                let mut edge = begin_2.op_deref();
                let user = edge.from();
                if Node::id(user) <= max_id {
                    Edge::UpdateTo(&raw mut edge, replacement);
                    // Don't revisit this node if it refers to itself.
                    if user != node {
                        Self::Revisit(this, user);
                    }
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_2);
            }
            // Unlink {node} if it's no longer used.
            if Node_Uses::empty(&Node::uses(node)) {
                Node::Kill(node);
            }
            // If there was a replacement, reduce it after popping {node}.
            Self::Recurse(this, replacement);
        }
    }

    /// Replace value uses of {node} with {value} and effect uses of {node} with
    /// {effect}. If {effect == nullptr}, then use the effect input to {node}. All
    /// control uses will be relaxed assuming {node} cannot throw.
    pub unsafe fn ReplaceWithValue(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
    ) {
        if effect.is_null() && Operator::EffectInputCount(Node::op(node)) > 0 {
            effect = NodeProperties::GetEffectInput(node, 0);
        }
        if control.is_null() && Operator::ControlInputCount(Node::op(node)) > 0 {
            control = NodeProperties::GetControlInput(node, 0);
        }
        // Requires distinguishing between value, effect and control edges.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            let user = edge.from();
            if NodeProperties::IsControlEdge(edge) {
                if Node::opcode(user) == IrOpcode::kIfSuccess {
                    Self::Replace(this, user, control);
                } else if Node::opcode(user) == IrOpcode::kIfException {
                    Edge::UpdateTo(&raw mut edge, (*this).dead_);
                    Self::Revisit(this, user);
                } else {
                    Edge::UpdateTo(&raw mut edge, control);
                    Self::Revisit(this, user);
                }
            } else if NodeProperties::IsEffectEdge(edge) {
                Edge::UpdateTo(&raw mut edge, effect);
                Self::Revisit(this, user);
            } else {
                Edge::UpdateTo(&raw mut edge, value);
                Self::Revisit(this, user);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
    }

    /// Node stack operations.
    pub unsafe fn Pop(this: *mut Self) {
        let node =
            (*__Cr_stack_NodeState_ZoneDeque_NodeState_f428c::__Cr_top_ce181::<32>(&raw mut (*this).stack_.base)).node;
        NodeMarker::<u8>::Set_State(&raw mut (*this).state_, node, graph_reducer_state::kVisited);
        __Cr_stack_NodeState_ZoneDeque_NodeState_f428c::__Cr_pop_ab3a7::<32>(&raw mut (*this).stack_.base);
    }

    pub unsafe fn Push(this: *mut Self, node: *mut Node) {
        NodeMarker::<u8>::Set_State(&raw mut (*this).state_, node, graph_reducer_state::kOnStack);
        __Cr_stack_NodeState_ZoneDeque_NodeState_f428c::__Cr_push_T_fe67f::<32>(
            &raw mut (*this).stack_.base,
            &mut GraphReducer_NodeState { node, input_index: 0 },
        );
    }

    /// Revisit queue operations.
    pub unsafe fn Recurse(this: *mut Self, node: *mut Node) -> bool {
        if NodeMarker::<u8>::compiler_Get_Node_ptr_55569(&raw mut (*this).state_, node) > graph_reducer_state::kRevisit
        {
            return false;
        }
        Self::Push(this, node);
        true
    }

    pub unsafe fn Revisit(this: *mut Self, node: *mut Node) {
        if NodeMarker::<u8>::compiler_Get_Node_ptr_55569(&raw mut (*this).state_, node) == graph_reducer_state::kVisited
        {
            NodeMarker::<u8>::Set_State(&raw mut (*this).state_, node, graph_reducer_state::kRevisit);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(&raw mut (*this).revisit_.base, &raw const node);
        }
    }
}

/// Possible outcomes for decisions.
pub type Decision = u8;
pub mod decision {
    pub const kUnknown: u8 = 0;
    pub const kTrue: u8 = 1;
    pub const kFalse: u8 = 2;
}

/// Represents the result of trying to reduce a node in the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reduction {
    pub replacement_: *mut Node,
}

impl Reduction {
    #[inline]
    pub unsafe fn new(replacement: *mut Node) -> Self { Self { replacement_: replacement } }

    #[inline]
    pub unsafe fn replacement(self) -> *mut Node { self.replacement_ }

    #[inline]
    pub unsafe fn Changed(self) -> bool { !self.replacement().is_null() }

    #[inline]
    pub unsafe fn FollowedBy(self, next: Self) -> Self {
        if next.Changed() {
            return next;
        }
        self
    }
}

/// A reducer can reduce or simplify a given node based on its operator and
/// inputs. This class functions as an extension point for the graph reducer for
/// language-specific reductions (e.g. reduction based on types or constant
/// folding of low-level operators) can be integrated into the graph reduction
/// phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer_vtable {
    pub destroy: unsafe fn(*mut Reducer),
    pub delete: unsafe fn(*mut Reducer),
    pub reducer_name: unsafe fn(*const Reducer) -> *const i8,
    pub Finalize: unsafe fn(*mut Reducer),
    pub Reduce: unsafe fn(*mut Reducer, *mut Node) -> Reduction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer {
    pub vptr: *const rt::Table,
}

pub static Reducer_VTABLE: rt::Const<(rt::VTable<Reducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Reducer_vtable {
        destroy: Reducer::dtor,
        delete: |p0| unsafe {
            Reducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        Finalize: Reducer::Finalize,
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl Reducer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Reducer_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Helper functions for subclasses to produce reductions for a node.
    #[inline]
    pub unsafe fn NoChange() -> Reduction { Reduction::new(std::ptr::null_mut::<Node>()) }

    #[inline]
    pub unsafe fn Replace(node: *mut Node) -> Reduction { Reduction::new(node) }

    #[inline]
    pub unsafe fn Changed(node: *mut Node) -> Reduction { Reduction::new(node) }
}

/// An advanced reducer can also edit the graphs by changing and replacing nodes
/// other than the one currently being reduced.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducer {
    pub base: Reducer,
    pub editor_: *mut AdvancedReducer_Editor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducer_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducer),
    pub delete: unsafe fn(*mut AdvancedReducer),
    pub reducer_name: unsafe fn(*const AdvancedReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut AdvancedReducer),
    pub Reduce: unsafe fn(*mut AdvancedReducer, *mut Node) -> Reduction,
}

pub static AdvancedReducer_VTABLE: rt::Const<(rt::VTable<AdvancedReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducer_vtable {
        destroy: AdvancedReducer::dtor,
        delete: |p0| unsafe {
            AdvancedReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl AdvancedReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }
}

/// Observe the actions of this reducer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducer_Editor_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducer_Editor),
    pub delete: unsafe fn(*mut AdvancedReducer_Editor),
    pub Replace: unsafe fn(*mut AdvancedReducer_Editor, *mut Node, *mut Node),
    pub Replace_2: unsafe fn(*mut AdvancedReducer_Editor, *mut Node, *mut Node, u32),
    pub Revisit: unsafe fn(*mut AdvancedReducer_Editor, *mut Node),
    pub ReplaceWithValue: unsafe fn(*mut AdvancedReducer_Editor, *mut Node, *mut Node, *mut Node, *mut Node),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducer_Editor {
    pub vptr: *const rt::Table,
}

pub static AdvancedReducer_Editor_VTABLE: rt::Const<(rt::VTable<AdvancedReducer_Editor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AdvancedReducer_Editor_vtable {
            destroy: AdvancedReducer_Editor::dtor,
            delete: |p0| unsafe {
                AdvancedReducer_Editor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Replace: |p0, p1, p2| rt::pure_virtual(),
            Replace_2: |p0, p1, p2, p3| rt::pure_virtual(),
            Revisit: |p0, p1| rt::pure_virtual(),
            ReplaceWithValue: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl AdvancedReducer_Editor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const AdvancedReducer_Editor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl AdvancedReducer {
    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor) -> Self {
        let mut this = Self { base: Reducer::new(), editor_: editor };
        this.base.vptr = &raw const AdvancedReducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// Helper functions for subclasses to produce reductions for a node.
    #[inline]
    pub unsafe fn Replace(node: *mut Node) -> Reduction { Reducer::Replace(node) }

    /// Helper functions for subclasses to edit the graph.
    #[inline]
    pub unsafe fn Replace_Node_ptr_Node_ptr(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        ((**((*this).editor_ as *const *const AdvancedReducer_Editor_vtable)).Replace)(
            (*this).editor_,
            node,
            replacement,
        );
    }

    #[inline]
    pub unsafe fn Replace_Node_ptr_Node_ptr_u32(this: *mut Self, node: *mut Node, replacement: *mut Node, max_id: u32) {
        ((**((*this).editor_ as *const *const AdvancedReducer_Editor_vtable)).Replace_2)(
            (*this).editor_,
            node,
            replacement,
            max_id,
        );
    }

    #[inline]
    pub unsafe fn Revisit(this: *mut Self, node: *mut Node) {
        ((**((*this).editor_ as *const *const AdvancedReducer_Editor_vtable)).Revisit)((*this).editor_, node);
    }

    #[inline]
    pub unsafe fn ReplaceWithValue(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) {
        ((**((*this).editor_ as *const *const AdvancedReducer_Editor_vtable)).ReplaceWithValue)(
            (*this).editor_,
            node,
            value,
            effect,
            control,
        );
    }

    /// Relax the effects of {node} by immediately replacing effect and control
    /// uses of {node} with the effect and control input to {node}.
    /// TODO(turbofan): replace the effect input to {node} with {graph->start()}.
    #[inline]
    pub unsafe fn RelaxEffectsAndControls(this: *mut Self, node: *mut Node) {
        Self::ReplaceWithValue(this, node, node, std::ptr::null_mut::<Node>(), std::ptr::null_mut::<Node>());
    }

    /// Relax the control uses of {node} by immediately replacing them with the
    /// either the given {control} node, or the control input to {node}.
    #[inline]
    pub unsafe fn RelaxControls(this: *mut Self, node: *mut Node, control: *mut Node) {
        Self::ReplaceWithValue(this, node, node, node, control);
    }

    #[inline]
    pub unsafe fn MergeControlToEnd(
        this: *mut Self,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        node: *mut Node,
    ) {
        NodeProperties::MergeControlToEnd(graph, common, node);
        Self::Revisit(this, TFGraph::end(graph));
    }
}

/// Performs an iterative reduction of a node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducer {
    pub base: AdvancedReducer_Editor,
    pub graph_: *mut TFGraph,
    pub dead_: *mut Node,
    pub state_: NodeMarker<u8>,
    pub reducers_: ZoneVector<*mut Reducer>,
    pub revisit_: ZoneQueue<*mut Node>,
    pub stack_: ZoneStack<GraphReducer_NodeState>,
    pub tick_counter_: *mut TickCounter,
    pub broker_: *mut JSHeapBroker,
    pub observe_node_manager_: *mut ObserveNodeManager,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducer_vtable {
    pub destroy: unsafe fn(*mut GraphReducer),
    pub delete: unsafe fn(*mut GraphReducer),
    pub Replace: unsafe fn(*mut GraphReducer, *mut Node, *mut Node),
    pub Replace_2: unsafe fn(*mut GraphReducer, *mut Node, *mut Node, u32),
    pub Revisit: unsafe fn(*mut GraphReducer, *mut Node),
    pub ReplaceWithValue: unsafe fn(*mut GraphReducer, *mut Node, *mut Node, *mut Node, *mut Node),
}

impl rt::Destroy for GraphReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphReducer) { GraphReducer::dtor(this) }
}

pub static GraphReducer_VTABLE: rt::Const<(rt::VTable<GraphReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GraphReducer_vtable {
        destroy: GraphReducer::dtor,
        delete: |p0| unsafe {
            GraphReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Replace: GraphReducer::Replace,
        Replace_2: GraphReducer::Replace_u32,
        Revisit: GraphReducer::Revisit,
        ReplaceWithValue: GraphReducer::ReplaceWithValue,
    },
},));

impl GraphReducer {
    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducer_NodeState {
    pub node: *mut Node,
    pub input_index: i32,
}

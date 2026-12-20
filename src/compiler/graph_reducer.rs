// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-reducer.cc, src/compiler/graph-reducer.h

use std::ptr;
use crate::lib::ostream::{ostream, shl, shl_3, shl_4};
use crate::lib::queue::queue;
use crate::lib::stack::stack;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::node::{Edge, Node, NodeUses, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::ostream::endl;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeDeque, ZoneDeque, ZoneQueue, ZoneStack, ZoneVector};

/// Possible outcomes for decisions.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Unknown,
    True,
    False,
}

/// Represents the result of trying to reduce a node in the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reduction {
    pub replacement: *mut Node,
}

impl Reduction {
    #[inline]
    pub unsafe fn new(replacement: *mut Node) -> Self { Self { replacement } }

    #[inline]
    pub unsafe fn replacement(self) -> *mut Node { self.replacement }

    #[inline]
    pub unsafe fn changed(self) -> bool { !self.replacement().is_null() }

    #[inline]
    pub unsafe fn followed_by(self, next: Self) -> Self {
        if next.changed() {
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
pub struct Reducer {
    pub vptr: *const rt::Table,
}

impl Reducer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(REDUCER_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Only used for tracing, when using the --trace_turbo_reduction flag.
    #[inline(always)]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        ((**(this as *const *const ReducerVtable)).reducer_name)(this)
    }

    /// Helper functions for subclasses to produce reductions for a node.
    #[inline]
    pub unsafe fn no_change() -> Reduction { Reduction::new(ptr::null_mut()) }

    #[inline]
    pub unsafe fn replace(node: *mut Node) -> Reduction { Reduction::new(node) }

    #[inline]
    pub unsafe fn changed(node: *mut Node) -> Reduction { Reduction::new(node) }

    #[inline(always)]
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        ((**(this as *const *const ReducerVtable)).reduce)(this, node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerVtable {
    pub destroy: unsafe fn(*mut Reducer),
    pub delete: unsafe fn(*mut Reducer),
    pub reducer_name: unsafe fn(*const Reducer) -> *const i8,
    pub finalize: unsafe fn(*mut Reducer),
    pub reduce: unsafe fn(*mut Reducer, *mut Node) -> Reduction,
}

pub static REDUCER_VTABLE: rt::Const<(rt::VTable<ReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReducerVtable {
        destroy: Reducer::destroy,
        delete: |p0| unsafe {
            Reducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        finalize: Reducer::finalize,
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

/// An advanced reducer can also edit the graphs by changing and replacing nodes
/// other than the one currently being reduced.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducer {
    pub base: Reducer,
    pub editor: *mut AdvancedReducerEditor,
}

impl AdvancedReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

/// Observe the actions of this reducer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerEditor {
    pub vptr: *const rt::Table,
}

impl AdvancedReducerEditor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Replace {node} with {replacement}.
    #[inline(always)]
    pub unsafe fn replace(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        ((**(this as *const *const AdvancedReducerEditorVtable)).replace)(this, node, replacement)
    }

    #[inline(always)]
    pub unsafe fn replace_with_max_id(this: *mut Self, node: *mut Node, replacement: *mut Node, max_id: u32) {
        ((**(this as *const *const AdvancedReducerEditorVtable)).replace_2)(this, node, replacement, max_id)
    }

    /// Revisit the {node} again later.
    #[inline(always)]
    pub unsafe fn revisit(this: *mut Self, node: *mut Node) {
        ((**(this as *const *const AdvancedReducerEditorVtable)).revisit)(this, node)
    }

    /// Replace value uses of {node} with {value} and effect uses of {node} with
    /// {effect}. If {effect == nullptr}, then use the effect input to {node}.
    /// All control uses will be relaxed assuming {node} cannot throw.
    #[inline(always)]
    pub unsafe fn replace_with_value(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) {
        ((**(this as *const *const AdvancedReducerEditorVtable)).replace_with_value)(this, node, value, effect, control)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerEditorVtable {
    pub destroy: unsafe fn(*mut AdvancedReducerEditor),
    pub delete: unsafe fn(*mut AdvancedReducerEditor),
    pub replace: unsafe fn(*mut AdvancedReducerEditor, *mut Node, *mut Node),
    pub replace_2: unsafe fn(*mut AdvancedReducerEditor, *mut Node, *mut Node, u32),
    pub revisit: unsafe fn(*mut AdvancedReducerEditor, *mut Node),
    pub replace_with_value: unsafe fn(*mut AdvancedReducerEditor, *mut Node, *mut Node, *mut Node, *mut Node),
}

impl AdvancedReducerEditor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(ADVANCED_REDUCER_EDITOR_VTABLE) } }
}

pub static ADVANCED_REDUCER_EDITOR_VTABLE: rt::Const<(rt::VTable<AdvancedReducerEditorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AdvancedReducerEditorVtable {
            destroy: AdvancedReducerEditor::destroy,
            delete: |p0| unsafe {
                AdvancedReducerEditor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            replace: |p0, p1, p2| rt::pure_virtual(),
            replace_2: |p0, p1, p2, p3| rt::pure_virtual(),
            revisit: |p0, p1| rt::pure_virtual(),
            replace_with_value: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl AdvancedReducer {
    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor) -> Self {
        let mut this = Self { base: Reducer::new(), editor };
        this.base.vptr = rt::table!(ADVANCED_REDUCER_VTABLE);
        this
    }

    /// Helper functions for subclasses to produce reductions for a node.
    #[inline]
    pub unsafe fn replace(node: *mut Node) -> Reduction { Reducer::replace(node) }

    /// Helper functions for subclasses to edit the graph.
    #[inline]
    pub unsafe fn replace_with_replacement(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        rt::dcheck!(!(*this).editor.is_null());
        AdvancedReducerEditor::replace((*this).editor, node, replacement);
    }

    #[inline]
    pub unsafe fn replace_with_replacement_and_max_id(
        this: *mut Self,
        node: *mut Node,
        replacement: *mut Node,
        max_id: u32,
    ) {
        AdvancedReducerEditor::replace_with_max_id((*this).editor, node, replacement, max_id);
    }

    #[inline]
    pub unsafe fn revisit(this: *mut Self, node: *mut Node) {
        rt::dcheck!(!(*this).editor.is_null());
        AdvancedReducerEditor::revisit((*this).editor, node);
    }

    #[inline]
    pub unsafe fn replace_with_value(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        effect: *mut Node,
        control: *mut Node,
    ) {
        rt::dcheck!(!(*this).editor.is_null());
        AdvancedReducerEditor::replace_with_value((*this).editor, node, value, effect, control);
    }

    /// Relax the effects of {node} by immediately replacing effect and control
    /// uses of {node} with the effect and control input to {node}.
    /// TODO(turbofan): replace the effect input to {node} with {graph->start()}.
    #[inline]
    pub unsafe fn relax_effects_and_controls(this: *mut Self, node: *mut Node) {
        Self::replace_with_value(this, node, node, ptr::null_mut(), ptr::null_mut());
    }

    /// Relax the control uses of {node} by immediately replacing them with the
    /// either the given {control} node, or the control input to {node}.
    #[inline]
    pub unsafe fn relax_controls(this: *mut Self, node: *mut Node, control: *mut Node) {
        Self::replace_with_value(this, node, node, node, control);
    }

    #[inline]
    pub unsafe fn merge_control_to_end(
        this: *mut Self,
        graph: *mut TFGraph,
        common: *mut CommonOperatorBuilder,
        node: *mut Node,
    ) {
        NodeProperties::merge_control_to_end(graph, common, node);
        Self::revisit(this, TFGraph::end(graph));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerVtable {
    pub destroy: unsafe fn(*mut AdvancedReducer),
    pub delete: unsafe fn(*mut AdvancedReducer),
    pub reducer_name: unsafe fn(*const AdvancedReducer) -> *const i8,
    pub finalize: unsafe fn(*mut AdvancedReducer),
    pub reduce: unsafe fn(*mut AdvancedReducer, *mut Node) -> Reduction,
}

pub static ADVANCED_REDUCER_VTABLE: rt::Const<(rt::VTable<AdvancedReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AdvancedReducerVtable {
        destroy: AdvancedReducer::destroy,
        delete: |p0| unsafe {
            AdvancedReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

/// Performs an iterative reduction of a node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducer {
    pub base: AdvancedReducerEditor,
    pub graph: *mut TFGraph,
    pub dead: *mut Node,
    pub state: NodeMarker<GraphReducerState>,
    pub reducers: ZoneVector<*mut Reducer>,
    pub revisit: ZoneQueue<*mut Node>,
    pub stack: ZoneStack<GraphReducerNodeState>,
    pub tick_counter: *mut TickCounter,
    pub broker: *mut JSHeapBroker,
    pub observe_node_manager: *mut ObserveNodeManager,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerNodeState {
    pub node: *mut Node,
    pub input_index: i32,
}

impl GraphReducer {
    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { (*this).graph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerVtable {
    pub destroy: unsafe fn(*mut GraphReducer),
    pub delete: unsafe fn(*mut GraphReducer),
    pub replace: unsafe fn(*mut GraphReducer, *mut Node, *mut Node),
    pub replace_2: unsafe fn(*mut GraphReducer, *mut Node, *mut Node, u32),
    pub revisit: unsafe fn(*mut GraphReducer, *mut Node),
    pub replace_with_value: unsafe fn(*mut GraphReducer, *mut Node, *mut Node, *mut Node, *mut Node),
}

impl rt::Destroy for GraphReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphReducer) { GraphReducer::destroy(this) }
}

pub static GRAPH_REDUCER_VTABLE: rt::Const<(rt::VTable<GraphReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphReducerVtable {
        destroy: GraphReducer::destroy,
        delete: |p0| unsafe {
            GraphReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        replace: GraphReducer::replace,
        replace_2: GraphReducer::replace_with_max_id,
        revisit: GraphReducer::revisit,
        replace_with_value: GraphReducer::replace_with_value,
    },
},));

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphReducerState {
    Unvisited,
    Revisit,
    OnStack,
    Visited,
}

impl GraphReducerState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Visited as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Reducer {
    #[inline(always)]
    pub unsafe fn dyn_finalize(this: *mut Self) { ((**(this as *const *const ReducerVtable)).finalize)(this) }

    /// Invoked by the {GraphReducer} when all nodes are done.  Can be used to
    /// do additional reductions at the end, which in turn can cause a new round
    /// of reductions.
    pub unsafe fn finalize(this: *mut Self) {}

    /// Try to reduce a node if possible.
    pub unsafe fn reduce_with_observe_node_manager(
        this: *mut Self,
        node: *mut Node,
        observe_node_manager: *mut ObserveNodeManager,
    ) -> Reduction {
        let reduction = Self::reduce(this, node);
        if !observe_node_manager.is_null() && reduction.changed() {
            ObserveNodeManager::on_node_changed(
                observe_node_manager,
                Self::reducer_name(this),
                node,
                reduction.replacement(),
            );
        }
        reduction
    }
}

impl GraphReducer {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        graph: *mut TFGraph,
        tick_counter: *mut TickCounter,
        broker: *mut JSHeapBroker,
        dead: *mut Node,
        observe_node_manager: *mut ObserveNodeManager,
    ) {
        *(this as *mut AdvancedReducerEditor) = AdvancedReducerEditor::new();
        (*this).base.vptr = rt::table!(GRAPH_REDUCER_VTABLE);
        (*this).graph = graph;
        (*this).dead = dead;
        NodeMarker::construct(&raw mut (*this).state, graph, 4);
        (*this).reducers = ZoneVector::new(zone);
        (*this).revisit = ZoneQueue::new(zone);
        (*this).stack = ZoneStack::new(zone);
        (*this).tick_counter = tick_counter;
        (*this).broker = broker;
        (*this).observe_node_manager = observe_node_manager;
        if !dead.is_null() {
            NodeProperties::set_type((*this).dead, Type::none());
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(GRAPH_REDUCER_VTABLE);
        ZoneStack::destroy::<32, 32>(&raw mut (*this).stack);
        ZoneQueue::destroy::<64, 64>(&raw mut (*this).revisit);
        AdvancedReducerEditor::destroy(this as *mut AdvancedReducerEditor);
    }

    pub unsafe fn add_reducer(this: *mut Self, reducer: *mut Reducer) {
        ZoneVector::push_back_copy(&raw mut (*this).reducers, &raw const reducer);
    }

    /// Reduce a single node.
    pub unsafe fn reduce_node(this: *mut Self, mut node: *mut Node) {
        // DCHECK(stack.empty());
        // DCHECK(revisit.empty());
        Self::push(this, node);
        loop {
            if !stack::<GraphReducerNodeState, ZoneDeque<GraphReducerNodeState>>::empty(&raw const (*this).stack.base) {
                // Process the node on the top of the stack, potentially pushing more or
                // popping the node off the stack.
                Self::reduce_top(this);
            } else if !queue::<*mut Node, NodeDeque>::empty(&raw const (*this).revisit.base) {
                // If the stack becomes empty, revisit any nodes in the revisit queue.
                node = *queue::<*mut Node, NodeDeque>::front(&raw mut (*this).revisit.base);
                queue::<*mut Node, NodeDeque>::pop::<64>(&raw mut (*this).revisit.base);
                if matches!(
                    NodeMarker::<GraphReducerState>::get(&raw mut (*this).state, node),
                    GraphReducerState::Revisit
                ) {
                    // state can change while in queue.
                    Self::push(this, node);
                }
            } else {
                // Run all finalizers.
                for reducer in rt::values(
                    ZoneVector::begin_mut(&raw mut (*this).reducers),
                    ZoneVector::end_mut(&raw mut (*this).reducers),
                ) {
                    Reducer::dyn_finalize(reducer);
                }
                // Check if we have new nodes to revisit.
                if queue::<*mut Node, NodeDeque>::empty(&raw const (*this).revisit.base) {
                    break;
                }
            }
        }
        // DCHECK(revisit.empty());
        // DCHECK(stack.empty());
    }

    /// Reduce the whole graph.
    pub unsafe fn reduce_graph(this: *mut Self) { Self::reduce_node(this, TFGraph::end(Self::graph(this))); }

    /// Reduce a single node. Sets {*max_id} to the max node id before the last
    /// reducer step so that only nodes created by a replacing reducer exceed it.
    pub unsafe fn reduce(this: *mut Self, node: *mut Node, max_id: *mut u32) -> Reduction {
        let mut skip = ZoneVector::end_mut(&raw mut (*this).reducers);
        let mut i = ZoneVector::begin_mut(&raw mut (*this).reducers);
        while i != ZoneVector::end_mut(&raw mut (*this).reducers) {
            if i != skip {
                TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
                *max_id = TFGraph::node_count(Self::graph(this)).wrapping_sub(1) as u32;
                let reduction = Reducer::reduce_with_observe_node_manager(*i, node, (*this).observe_node_manager);
                if !reduction.changed() {
                    // No change from this reducer.
                } else if reduction.replacement() == node {
                    // {replacement} == {node} represents an in-place reduction. Rerun
                    // all the other reducers for this node, as now there may be more
                    // opportunities for reduction.
                    if V8_FLAGS.trace_turbo_reduction.to_value() {
                        rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                        // TODO(neis): Disallow racy handle dereference once we stop
                        // supporting --no-local-heaps --no-concurrent-inlining.
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            ostream::shl(
                                shl_4(
                                    shl(
                                        shl_3::<_, *const Node>(
                                            shl::<StdoutStream, _>(t.live(), rt::literal(b"- In-place update of #\0")),
                                            node,
                                        ),
                                        rt::literal(b" by reducer \0"),
                                    ),
                                    Reducer::reducer_name(*i),
                                ) as *mut ostream,
                                Some(endl),
                            );
                        }
                    }
                    skip = i;
                    i = ZoneVector::begin_mut(&raw mut (*this).reducers);
                    continue;
                } else {
                    // {node} was replaced by another node.
                    if V8_FLAGS.trace_turbo_reduction.to_value() {
                        rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                        // TODO(neis): Disallow racy handle dereference once we stop
                        // supporting --no-local-heaps --no-concurrent-inlining.
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            ostream::shl(
                                shl_4(
                                    shl(
                                        shl_3::<_, *const Node>(
                                            shl(
                                                shl_3::<_, *const Node>(
                                                    shl::<StdoutStream, _>(
                                                        t.live(),
                                                        rt::literal(b"- Replacement of #\0"),
                                                    ),
                                                    node,
                                                ),
                                                rt::literal(b" with #\0"),
                                            ),
                                            reduction.replacement(),
                                        ),
                                        rt::literal(b" by reducer \0"),
                                    ),
                                    Reducer::reducer_name(*i),
                                ) as *mut ostream,
                                Some(endl),
                            );
                        }
                    }
                    return reduction;
                }
            }
            i = i.add(1);
        }
        if skip == ZoneVector::end_mut(&raw mut (*this).reducers) {
            // No change from any reducer.
            return Reducer::no_change();
        }
        // At least one reducer did some in-place reduction.
        Reducer::changed(node)
    }

    /// Reduce the node on top of the stack.
    pub unsafe fn reduce_top(this: *mut Self) {
        let entry = stack::top_mut_2::<32>(&raw mut (*this).stack.base);
        let node = (*entry).node;
        rt::dcheck!(matches!(
            NodeMarker::<GraphReducerState>::get(&raw mut (*this).state, node),
            GraphReducerState::OnStack
        ));
        if Node::is_dead(node) {
            // Node was killed while on stack.
            Self::pop(this);
            return;
        }
        let mut node_inputs = Node::inputs(node);
        // Recurse on an input if necessary.
        let start: i32 = if (*entry).input_index < node_inputs.count() { (*entry).input_index } else { 0 };
        for i in start..node_inputs.count() {
            let input = node_inputs.index(i);
            if input != node && Self::recurse(this, input) {
                (*entry).input_index = i + 1;
                return;
            }
        }
        for i in 0..start {
            let input = node_inputs.index(i);
            if input != node && Self::recurse(this, input) {
                (*entry).input_index = i + 1;
                return;
            }
        }
        // Remember the max node id before reduction.
        let initial_max_id = TFGraph::node_count(Self::graph(this)).wrapping_sub(1) as u32;
        let mut max_id = initial_max_id;
        // All inputs should be visited or on stack. Apply reductions to node.
        let reduction = Self::reduce(this, node, &raw mut max_id);
        // If there was no reduction, pop {node} and continue.
        if !reduction.changed() {
            Self::pop(this);
            return;
        }
        // Check if the reduction is an in-place update of the {node}.
        let replacement = reduction.replacement();
        if replacement == node {
            let range = Node::uses(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let user = begin.deref();
                rt::dcheck!(
                    !(user == node)
                        || !matches!(
                            NodeMarker::<GraphReducerState>::get(&raw mut (*this).state, node),
                            GraphReducerState::Visited
                        )
                );
                Self::revisit(this, user);
                UsesConstIterator::inc(&raw mut begin);
            }
            // In-place update of {node}, may need to recurse on an input.
            node_inputs = Node::inputs(node);
            for i in 0..node_inputs.count() {
                let input = node_inputs.index(i);
                if input != node && Self::recurse(this, input) {
                    (*entry).input_index = i + 1;
                    return;
                }
            }
        }
        // After reducing the node, pop it off the stack.
        Self::pop(this);
        // Check if we have a new replacement.
        if replacement != node {
            Self::replace_with_max_id(this, node, replacement, max_id);
            if Node::id(replacement) > initial_max_id && Node::id(replacement) <= max_id {
                // {replacement} was created by an earlier reducer in this Reduce() step,
                // so it has not been reduced yet.
                Self::recurse(this, replacement);
            }
        }
    }

    /// Replace {node} with {replacement}.
    pub unsafe fn replace(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        Self::replace_with_max_id(this, node, replacement, u32::MAX);
    }

    /// Replace all uses of {node} with {replacement} if the id of {replacement} is
    /// less than or equal to {max_id}. Otherwise, replace all uses of {node} whose
    /// id is less than or equal to {max_id} with the {replacement}.
    pub unsafe fn replace_with_max_id(this: *mut Self, node: *mut Node, replacement: *mut Node, max_id: u32) {
        if node == TFGraph::start(Self::graph(this)) {
            TFGraph::set_start(Self::graph(this), replacement);
        }
        if node == TFGraph::end(Self::graph(this)) {
            TFGraph::set_end(Self::graph(this), replacement);
        }
        if Node::id(replacement) <= max_id {
            // {replacement} is an old node, so unlink {node} and assume that
            // {replacement} was already reduced and finish.
            let range = Node::use_edges(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let mut edge = begin.deref();
                let user = edge.from();
                Edge::update_to(&raw mut edge, replacement);
                // Don't revisit this node if it refers to itself.
                if user != node {
                    Self::revisit(this, user);
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
            Node::kill(node);
        } else {
            // Replace all old uses of {node} with {replacement}, but allow new nodes
            // created by this reduction to use {node}.
            let range = Node::use_edges(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let mut edge = begin.deref();
                let user = edge.from();
                if Node::id(user) <= max_id {
                    Edge::update_to(&raw mut edge, replacement);
                    // Don't revisit this node if it refers to itself.
                    if user != node {
                        Self::revisit(this, user);
                    }
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
            // Unlink {node} if it's no longer used.
            if NodeUses::empty(&Node::uses(node)) {
                Node::kill(node);
            }
            // If there was a replacement, reduce it after popping {node}.
            Self::recurse(this, replacement);
        }
    }

    /// Replace value uses of {node} with {value} and effect uses of {node} with
    /// {effect}. If {effect == nullptr}, then use the effect input to {node}. All
    /// control uses will be relaxed assuming {node} cannot throw.
    pub unsafe fn replace_with_value(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
    ) {
        if effect.is_null() && Operator::effect_input_count(Node::op(node)) > 0 {
            effect = NodeProperties::get_effect_input(node, 0);
        }
        if control.is_null() && Operator::control_input_count(Node::op(node)) > 0 {
            control = NodeProperties::get_control_input(node, 0);
        }
        // Requires distinguishing between value, effect and control edges.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            let user = edge.from();
            rt::dcheck!(!Node::is_dead(user));
            if NodeProperties::is_control_edge(edge) {
                if matches!(Node::opcode(user), IrOpcodeValue::IfSuccess) {
                    Self::replace(this, user, control);
                } else if matches!(Node::opcode(user), IrOpcodeValue::IfException) {
                    rt::dcheck!(!(*this).dead.is_null());
                    Edge::update_to(&raw mut edge, (*this).dead);
                    Self::revisit(this, user);
                } else {
                    rt::dcheck!(!control.is_null());
                    Edge::update_to(&raw mut edge, control);
                    Self::revisit(this, user);
                }
            } else if NodeProperties::is_effect_edge(edge) {
                rt::dcheck!(!effect.is_null());
                Edge::update_to(&raw mut edge, effect);
                Self::revisit(this, user);
            } else {
                rt::dcheck!(!value.is_null());
                Edge::update_to(&raw mut edge, value);
                Self::revisit(this, user);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
    }

    /// Node stack operations.
    pub unsafe fn pop(this: *mut Self) {
        let node = (*stack::top_mut_2::<32>(&raw mut (*this).stack.base)).node;
        NodeMarker::<GraphReducerState>::set(&raw mut (*this).state, node, GraphReducerState::Visited);
        stack::<GraphReducerNodeState, ZoneDeque<GraphReducerNodeState>>::pop::<32>(&raw mut (*this).stack.base);
    }

    pub unsafe fn push(this: *mut Self, node: *mut Node) {
        rt::dcheck!(!matches!(
            NodeMarker::<GraphReducerState>::get(&raw mut (*this).state, node),
            GraphReducerState::OnStack
        ));
        NodeMarker::<GraphReducerState>::set(&raw mut (*this).state, node, GraphReducerState::OnStack);
        stack::<GraphReducerNodeState, ZoneDeque<GraphReducerNodeState>>::push::<32>(
            &raw mut (*this).stack.base,
            &mut GraphReducerNodeState { node, input_index: 0 },
        );
    }

    /// Revisit queue operations.
    pub unsafe fn recurse(this: *mut Self, node: *mut Node) -> bool {
        if NodeMarker::<GraphReducerState>::get(&raw mut (*this).state, node) as u8 > GraphReducerState::Revisit as u8 {
            return false;
        }
        Self::push(this, node);
        true
    }

    pub unsafe fn revisit(this: *mut Self, node: *mut Node) {
        if matches!(NodeMarker::<GraphReducerState>::get(&raw mut (*this).state, node), GraphReducerState::Visited) {
            NodeMarker::<GraphReducerState>::set(&raw mut (*this).state, node, GraphReducerState::Revisit);
            queue::<*mut Node, NodeDeque>::push_copy(&raw mut (*this).revisit.base, &raw const node);
        }
    }
}

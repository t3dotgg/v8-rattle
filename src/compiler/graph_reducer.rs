// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/graph-reducer.cc, src/compiler/graph-reducer.h

use std::ptr;
use crate::lib::ostream::{ostream, shl, shl_3, shl_4};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_marker::NodeMarker;
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneQueue, ZoneStack, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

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
    pub replacement: Ptr<Node>,
}

impl Reduction {
    #[inline]
    pub unsafe fn new(replacement: Ptr<Node>) -> Self { Self { replacement } }

    #[inline]
    pub unsafe fn replacement(self) -> Ptr<Node> { self.replacement }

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
    pub vptr: Ptr<rt::Table>,
}

impl Reducer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(REDUCER_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Only used for tracing, when using the --trace_turbo_reduction flag.
    #[inline(always)]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<ReducerVtable>>()).reducer_name)(self.p().raw()))
    }

    /// Helper functions for subclasses to produce reductions for a node.
    #[inline]
    pub unsafe fn no_change() -> Reduction { Reduction::new(Ptr::null()) }

    #[inline]
    pub unsafe fn replace(node: Ptr<Node>) -> Reduction { Reduction::new(node) }

    #[inline]
    pub unsafe fn changed(node: Ptr<Node>) -> Reduction { Reduction::new(node) }

    #[inline(always)]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        ((*self.p().cast::<Ptr<ReducerVtable>>()).reduce)(self.p().raw(), node.raw())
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| rt::pure_virtual(),
        finalize: |p0| unsafe { (*p0).finalize() },
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

/// An advanced reducer can also edit the graphs by changing and replacing nodes
/// other than the one currently being reduced.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducer {
    pub base: Reducer,
    pub editor: Ptr<AdvancedReducerEditor>,
}

rt::derives!(AdvancedReducer, base: Reducer);

impl AdvancedReducer {
    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }
}

/// Observe the actions of this reducer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerEditor {
    pub vptr: Ptr<rt::Table>,
}

impl AdvancedReducerEditor {
    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Replace {node} with {replacement}.
    #[inline(always)]
    pub unsafe fn replace(&self, node: Ptr<Node>, replacement: Ptr<Node>) {
        ((*self.p().cast::<Ptr<AdvancedReducerEditorVtable>>()).replace)(self.p().raw(), node.raw(), replacement.raw())
    }

    #[inline(always)]
    pub unsafe fn replace_with_max_id(&self, node: Ptr<Node>, replacement: Ptr<Node>, max_id: u32) {
        ((*self.p().cast::<Ptr<AdvancedReducerEditorVtable>>()).replace_2)(
            self.p().raw(),
            node.raw(),
            replacement.raw(),
            max_id,
        )
    }

    /// Revisit the {node} again later.
    #[inline(always)]
    pub unsafe fn revisit(&self, node: Ptr<Node>) {
        ((*self.p().cast::<Ptr<AdvancedReducerEditorVtable>>()).revisit)(self.p().raw(), node.raw())
    }

    /// Replace value uses of {node} with {value} and effect uses of {node} with
    /// {effect}. If {effect == nullptr}, then use the effect input to {node}.
    /// All control uses will be relaxed assuming {node} cannot throw.
    #[inline(always)]
    pub unsafe fn replace_with_value(&self, node: Ptr<Node>, value: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) {
        ((*self.p().cast::<Ptr<AdvancedReducerEditorVtable>>()).replace_with_value)(
            self.p().raw(),
            node.raw(),
            value.raw(),
            effect.raw(),
            control.raw(),
        )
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
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ADVANCED_REDUCER_EDITOR_VTABLE)) } }
}

pub static ADVANCED_REDUCER_EDITOR_VTABLE: rt::Const<(rt::VTable<AdvancedReducerEditorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AdvancedReducerEditorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            replace: |p0, p1, p2| rt::pure_virtual(),
            replace_2: |p0, p1, p2, p3| rt::pure_virtual(),
            revisit: |p0, p1| rt::pure_virtual(),
            replace_with_value: |p0, p1, p2, p3, p4| rt::pure_virtual(),
        },
    },));

impl AdvancedReducer {
    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>) -> Self {
        let mut this = Self { base: Reducer::new(), editor };
        this.vptr = Ptr::new(rt::table!(ADVANCED_REDUCER_VTABLE));
        this
    }

    /// Helper functions for subclasses to produce reductions for a node.
    #[inline]
    pub unsafe fn replace(node: Ptr<Node>) -> Reduction { Reducer::replace(node) }

    /// Helper functions for subclasses to edit the graph.
    #[inline]
    pub unsafe fn replace_with_replacement(&self, node: Ptr<Node>, replacement: Ptr<Node>) {
        rt::dcheck!(!self.editor.is_null());
        self.editor.replace(node, replacement);
    }

    #[inline]
    pub unsafe fn replace_with_replacement_and_max_id(&self, node: Ptr<Node>, replacement: Ptr<Node>, max_id: u32) {
        self.editor.replace_with_max_id(node, replacement, max_id);
    }

    #[inline]
    pub unsafe fn revisit(&self, node: Ptr<Node>) {
        rt::dcheck!(!self.editor.is_null());
        self.editor.revisit(node);
    }

    #[inline]
    pub unsafe fn replace_with_value(&self, node: Ptr<Node>, value: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) {
        rt::dcheck!(!self.editor.is_null());
        self.editor.replace_with_value(node, value, effect, control);
    }

    /// Relax the effects of {node} by immediately replacing effect and control
    /// uses of {node} with the effect and control input to {node}.
    /// TODO(turbofan): replace the effect input to {node} with {graph->start()}.
    #[inline]
    pub unsafe fn relax_effects_and_controls(&self, node: Ptr<Node>) {
        self.replace_with_value(node, node, Ptr::null(), Ptr::null());
    }

    /// Relax the control uses of {node} by immediately replacing them with the
    /// either the given {control} node, or the control input to {node}.
    #[inline]
    pub unsafe fn relax_controls(&self, node: Ptr<Node>, control: Ptr<Node>) {
        self.replace_with_value(node, node, node, control);
    }

    #[inline]
    pub unsafe fn merge_control_to_end(
        &self,
        graph: Ptr<TFGraph>,
        common: Ptr<CommonOperatorBuilder>,
        node: Ptr<Node>,
    ) {
        NodeProperties::merge_control_to_end(graph, common, node);
        self.revisit(graph.end());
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| rt::pure_virtual(),
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

/// Performs an iterative reduction of a node graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducer {
    pub base: AdvancedReducerEditor,
    pub graph: Ptr<TFGraph>,
    pub dead: Ptr<Node>,
    pub state: NodeMarker<GraphReducerState>,
    pub reducers: ZoneVector<Ptr<Reducer>>,
    pub revisit: ZoneQueue<Ptr<Node>>,
    pub stack: ZoneStack<GraphReducerNodeState>,
    pub tick_counter: Ptr<TickCounter>,
    pub broker: Ptr<JSHeapBroker>,
    pub observe_node_manager: Ptr<ObserveNodeManager>,
}

rt::derives!(GraphReducer, base: AdvancedReducerEditor);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphReducerNodeState {
    pub node: Ptr<Node>,
    pub input_index: i32,
}

impl GraphReducer {
    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.graph }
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
    unsafe fn destroy(this: *mut GraphReducer) { GraphReducer::destroy(&*this) }
}

pub static GRAPH_REDUCER_VTABLE: rt::Const<(rt::VTable<GraphReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        replace: |p0, p1, p2| unsafe { (*p0).replace(Ptr::new(p1), Ptr::new(p2)) },
        replace_2: |p0, p1, p2, p3| unsafe { (*p0).replace_with_max_id(Ptr::new(p1), Ptr::new(p2), p3) },
        revisit: |p0, p1| unsafe { (*p0).revisit(Ptr::new(p1)) },
        replace_with_value: |p0, p1, p2, p3, p4| unsafe {
            (*p0).replace_with_value(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3), Ptr::new(p4))
        },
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
    pub unsafe fn dyn_finalize(&self) { ((*self.p().cast::<Ptr<ReducerVtable>>()).finalize)(self.p().raw()) }

    /// Invoked by the {GraphReducer} when all nodes are done.  Can be used to
    /// do additional reductions at the end, which in turn can cause a new round
    /// of reductions.
    pub unsafe fn finalize(&self) {}

    /// Try to reduce a node if possible.
    pub unsafe fn reduce_with_observe_node_manager(
        &self,
        node: Ptr<Node>,
        observe_node_manager: Ptr<ObserveNodeManager>,
    ) -> Reduction {
        let reduction = self.reduce(node);
        if !observe_node_manager.is_null() && reduction.changed() {
            observe_node_manager.on_node_changed(self.reducer_name(), node, reduction.replacement());
        }
        reduction
    }
}

impl GraphReducer {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        graph: Ptr<TFGraph>,
        tick_counter: Ptr<TickCounter>,
        broker: Ptr<JSHeapBroker>,
        dead: Ptr<Node>,
        observe_node_manager: Ptr<ObserveNodeManager>,
    ) {
        *self.p().cast::<AdvancedReducerEditor>().m() = AdvancedReducerEditor::new();
        self.m().vptr = Ptr::new(rt::table!(GRAPH_REDUCER_VTABLE));
        self.m().graph = graph;
        self.m().dead = dead;
        self.state.construct(graph, 4);
        self.m().reducers = ZoneVector::<Ptr<Reducer>>::new(zone);
        self.m().revisit = ZoneQueue::<Ptr<Node>>::new(zone);
        self.m().stack = ZoneStack::<GraphReducerNodeState>::new(zone);
        self.m().tick_counter = tick_counter;
        self.m().broker = broker;
        self.m().observe_node_manager = observe_node_manager;
        if !dead.is_null() {
            NodeProperties::set_type(self.dead, Type::none());
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(GRAPH_REDUCER_VTABLE));
        self.stack.destroy::<32, 32>();
        self.revisit.destroy::<64, 64>();
        AdvancedReducerEditor::destroy(self);
    }

    pub unsafe fn add_reducer(&self, reducer: Ptr<Reducer>) { self.reducers.push_back_copy(reducer.p()); }

    /// Reduce a single node.
    pub unsafe fn reduce_node(&self, mut node: Ptr<Node>) {
        // DCHECK(stack.empty());
        // DCHECK(revisit.empty());
        self.push(node);
        loop {
            if !self.stack.empty() {
                // Process the node on the top of the stack, potentially pushing more or
                // popping the node off the stack.
                self.reduce_top();
            } else if !self.revisit.empty() {
                // If the stack becomes empty, revisit any nodes in the revisit queue.
                node = *self.revisit.front();
                self.revisit.pop();
                if matches!(self.state.get(node), GraphReducerState::Revisit) {
                    // state can change while in queue.
                    self.push(node);
                }
            } else {
                // Run all finalizers.
                for reducer in rt::values(self.reducers.begin_mut(), self.reducers.end_mut()) {
                    reducer.dyn_finalize();
                }
                // Check if we have new nodes to revisit.
                if self.revisit.empty() {
                    break;
                }
            }
        }
        // DCHECK(revisit.empty());
        // DCHECK(stack.empty());
    }

    /// Reduce the whole graph.
    pub unsafe fn reduce_graph(&self) { self.reduce_node(self.graph().end()); }

    /// Reduce a single node. Sets {*max_id} to the max node id before the last
    /// reducer step so that only nodes created by a replacing reducer exceed it.
    pub unsafe fn reduce(&self, node: Ptr<Node>, max_id: Ptr<u32>) -> Reduction {
        let mut skip = self.reducers.end_mut();
        let mut i = self.reducers.begin_mut();
        while i != self.reducers.end_mut() {
            if i != skip {
                self.tick_counter.tick_and_maybe_enter_safepoint();
                *max_id.m() = self.graph().node_count().wrapping_sub(1) as u32;
                let reduction = (*i).reduce_with_observe_node_manager(node, self.observe_node_manager);
                if !reduction.changed() {
                    // No change from this reducer.
                } else if reduction.replacement() == node {
                    // {replacement} == {node} represents an in-place reduction. Rerun
                    // all the other reducers for this node, as now there may be more
                    // opportunities for reduction.
                    if V8_FLAGS.trace_turbo_reduction.to_value() {
                        rt::object!(unparked = UnparkedScopeIfNeeded::construct(self.broker, true));
                        // TODO(neis): Disallow racy handle dereference once we stop
                        // supporting --no-local-heaps --no-concurrent-inlining.
                        rt::object!(t = StdoutStream::construct());
                        shl_4(
                            shl::<_, 13>(
                                shl_3(shl::<_, 23>(t, Ptr::new(rt::literal(b"- In-place update of #\0"))), node),
                                Ptr::new(rt::literal(b" by reducer \0")),
                            ),
                            (*i).reducer_name(),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    skip = i;
                    i = self.reducers.begin_mut();
                    continue;
                } else {
                    // {node} was replaced by another node.
                    if V8_FLAGS.trace_turbo_reduction.to_value() {
                        rt::object!(unparked = UnparkedScopeIfNeeded::construct(self.broker, true));
                        // TODO(neis): Disallow racy handle dereference once we stop
                        // supporting --no-local-heaps --no-concurrent-inlining.
                        rt::object!(t = StdoutStream::construct());
                        shl_4(
                            shl::<_, 13>(
                                shl_3(
                                    shl::<_, 8>(
                                        shl_3(shl::<_, 19>(t, Ptr::new(rt::literal(b"- Replacement of #\0"))), node),
                                        Ptr::new(rt::literal(b" with #\0")),
                                    ),
                                    reduction.replacement(),
                                ),
                                Ptr::new(rt::literal(b" by reducer \0")),
                            ),
                            (*i).reducer_name(),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    return reduction;
                }
            }
            i = i.add(1);
        }
        if skip == self.reducers.end_mut() {
            // No change from any reducer.
            return Reducer::no_change();
        }
        // At least one reducer did some in-place reduction.
        Reducer::changed(node)
    }

    /// Reduce the node on top of the stack.
    pub unsafe fn reduce_top(&self) {
        let entry = self.stack.top_mut_2();
        let node = entry.node;
        rt::dcheck!(matches!(self.state.get(node), GraphReducerState::OnStack));
        if node.is_dead() {
            // Node was killed while on stack.
            self.pop();
            return;
        }
        let mut node_inputs = node.inputs();
        // Recurse on an input if necessary.
        let start: i32 = if entry.input_index < node_inputs.count() { entry.input_index } else { 0 };
        for i in start..node_inputs.count() {
            let input = node_inputs.index(i);
            if input != node && self.recurse(input) {
                entry.m().input_index = i + 1;
                return;
            }
        }
        for i in 0..start {
            let input = node_inputs.index(i);
            if input != node && self.recurse(input) {
                entry.m().input_index = i + 1;
                return;
            }
        }
        // Remember the max node id before reduction.
        let initial_max_id = self.graph().node_count().wrapping_sub(1) as u32;
        let mut max_id = initial_max_id;
        // All inputs should be visited or on stack. Apply reductions to node.
        let reduction = self.reduce(node, max_id.p());
        // If there was no reduction, pop {node} and continue.
        if !reduction.changed() {
            self.pop();
            return;
        }
        // Check if the reduction is an in-place update of the {node}.
        let replacement = reduction.replacement();
        if replacement == node {
            let range = node.uses();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let user = begin.deref();
                rt::dcheck!(!(user == node) || !matches!(self.state.get(node), GraphReducerState::Visited));
                self.revisit(user);
                begin.inc();
            }
            // In-place update of {node}, may need to recurse on an input.
            node_inputs = node.inputs();
            for i in 0..node_inputs.count() {
                let input = node_inputs.index(i);
                if input != node && self.recurse(input) {
                    entry.m().input_index = i + 1;
                    return;
                }
            }
        }
        // After reducing the node, pop it off the stack.
        self.pop();
        // Check if we have a new replacement.
        if replacement != node {
            self.replace_with_max_id(node, replacement, max_id);
            if replacement.id() > initial_max_id && replacement.id() <= max_id {
                // {replacement} was created by an earlier reducer in this Reduce() step,
                // so it has not been reduced yet.
                self.recurse(replacement);
            }
        }
    }

    /// Replace {node} with {replacement}.
    pub unsafe fn replace(&self, node: Ptr<Node>, replacement: Ptr<Node>) {
        self.replace_with_max_id(node, replacement, u32::MAX);
    }

    /// Replace all uses of {node} with {replacement} if the id of {replacement} is
    /// less than or equal to {max_id}. Otherwise, replace all uses of {node} whose
    /// id is less than or equal to {max_id} with the {replacement}.
    pub unsafe fn replace_with_max_id(&self, node: Ptr<Node>, replacement: Ptr<Node>, max_id: u32) {
        if node == self.graph().start() {
            self.graph().set_start(replacement);
        }
        if node == self.graph().end() {
            self.graph().set_end(replacement);
        }
        if replacement.id() <= max_id {
            // {replacement} is an old node, so unlink {node} and assume that
            // {replacement} was already reduced and finish.
            let range = node.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                let user = edge.from();
                edge.update_to(replacement);
                // Don't revisit this node if it refers to itself.
                if user != node {
                    self.revisit(user);
                }
                begin.inc();
            }
            node.kill();
        } else {
            // Replace all old uses of {node} with {replacement}, but allow new nodes
            // created by this reduction to use {node}.
            let range = node.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                let user = edge.from();
                if user.id() <= max_id {
                    edge.update_to(replacement);
                    // Don't revisit this node if it refers to itself.
                    if user != node {
                        self.revisit(user);
                    }
                }
                begin.inc();
            }
            // Unlink {node} if it's no longer used.
            if node.uses().empty() {
                node.kill();
            }
            // If there was a replacement, reduce it after popping {node}.
            self.recurse(replacement);
        }
    }

    /// Replace value uses of {node} with {value} and effect uses of {node} with
    /// {effect}. If {effect == nullptr}, then use the effect input to {node}. All
    /// control uses will be relaxed assuming {node} cannot throw.
    pub unsafe fn replace_with_value(
        &self,
        node: Ptr<Node>,
        value: Ptr<Node>,
        mut effect: Ptr<Node>,
        mut control: Ptr<Node>,
    ) {
        if effect.is_null() && node.op().effect_input_count() > 0 {
            effect = NodeProperties::get_effect_input(node, 0);
        }
        if control.is_null() && node.op().control_input_count() > 0 {
            control = NodeProperties::get_control_input(node, 0);
        }
        // Requires distinguishing between value, effect and control edges.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            let user = edge.from();
            rt::dcheck!(!user.is_dead());
            if NodeProperties::is_control_edge(edge) {
                if matches!(user.opcode(), IrOpcodeValue::IfSuccess) {
                    self.replace(user, control);
                } else if matches!(user.opcode(), IrOpcodeValue::IfException) {
                    rt::dcheck!(!self.dead.is_null());
                    edge.update_to(self.dead);
                    self.revisit(user);
                } else {
                    rt::dcheck!(!control.is_null());
                    edge.update_to(control);
                    self.revisit(user);
                }
            } else if NodeProperties::is_effect_edge(edge) {
                rt::dcheck!(!effect.is_null());
                edge.update_to(effect);
                self.revisit(user);
            } else {
                rt::dcheck!(!value.is_null());
                edge.update_to(value);
                self.revisit(user);
            }
            begin.inc();
        }
    }

    /// Node stack operations.
    pub unsafe fn pop(&self) {
        let node = self.stack.top_mut_2().node;
        self.state.set(node, GraphReducerState::Visited);
        self.stack.pop::<32>();
    }

    pub unsafe fn push(&self, node: Ptr<Node>) {
        rt::dcheck!(!matches!(self.state.get(node), GraphReducerState::OnStack));
        self.state.set(node, GraphReducerState::OnStack);
        self.stack.push_move(Ptr::to(&mut GraphReducerNodeState { node, input_index: 0 }));
    }

    /// Revisit queue operations.
    pub unsafe fn recurse(&self, node: Ptr<Node>) -> bool {
        if self.state.get(node) as u8 > GraphReducerState::Revisit as u8 {
            return false;
        }
        self.push(node);
        true
    }

    pub unsafe fn revisit(&self, node: Ptr<Node>) {
        if matches!(self.state.get(node), GraphReducerState::Visited) {
            self.state.set(node, GraphReducerState::Revisit);
            self.revisit.push_copy(node.p());
        }
    }
}

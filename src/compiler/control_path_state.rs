// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-path-state.h

use std::ptr;
use crate::lib::utility::pair;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::functional_list::{Eq, FunctionalList};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

impl NodeUniqueness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::MultipleInstances as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeUniqueness {
    UniqueInstance,
    MultipleInstances,
}

/// Class for tracking information about path state. It is represented as a
/// linked list of {NodeState} blocks, each of which corresponds to a block of
/// code bewteen an IfTrue/IfFalse and a Merge. Each block is in turn represented
/// as a linked list of {NodeState}s.
/// If {node_uniqueness} is {MultipleInstances}, different states can be
/// assigned to the same node. The most recent state always takes precedence.
/// States still belong to a block and will be removed if the block gets merged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlPathState<NodeState, const NODE_UNIQUENESS: u32> {
    pub blocks: FunctionalList<FunctionalList<NodeState>>,
    /// This is an auxilliary data structure that provides fast lookups in the
    /// set of states. It should hold at any point that the contents of {blocks}
    /// and {states} is the same, which is implemented in
    /// {BlocksAndStatesInvariant}.
    pub states: PersistentMap<pair<Ptr<Node>, usize>, NodeState>,
}

impl<NodeState: Copy, const NODE_UNIQUENESS: u32> ControlPathState<NodeState, NODE_UNIQUENESS> {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self
    where
        NodeState: New,
    {
        Self { blocks: FunctionalList::new(), states: PersistentMap::new(zone, <NodeState as New>::new()) }
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.blocks.size() == 0 }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool
    where
        FunctionalList<NodeState>: Eq,
    {
        self.blocks.ne(other.blocks)
    }

    #[inline]
    pub unsafe fn depth(&self, depth_if_multiple_instances: usize) -> usize {
        if NODE_UNIQUENESS == NodeUniqueness::MultipleInstances as u32 { depth_if_multiple_instances } else { 0 }
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState<NodeState, const NODE_UNIQUENESS: u32> {
    pub base: AdvancedReducer,
    pub zone: Ptr<Zone>,
    /// Maps each control node to the node's current state.
    /// If the information is nullptr, then we have not calculated the information
    /// yet.
    pub node_states: NodeAuxData<ControlPathState<NodeState, NODE_UNIQUENESS>>,
    pub reduced: NodeAuxData<bool>,
}

rt::derives!([NodeState: Copy, const NODE_UNIQUENESS: u32] AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>, base: AdvancedReducer);

impl<NodeState: Copy, const NODE_UNIQUENESS: u32> AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS> {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn get_state(&self, node: Ptr<Node>) -> ControlPathState<NodeState, NODE_UNIQUENESS>
    where
        NodeState: New,
    {
        self.node_states.get_node(node)
    }

    #[inline]
    pub unsafe fn is_reduced(&self, node: Ptr<Node>) -> bool { self.reduced.get(node) }

    pub unsafe fn take_states_from_first_control(&self, node: Ptr<Node>) -> Reduction
    where
        NodeState: New,
        FunctionalList<NodeState>: Eq,
    {
        // We just propagate the information from the control input (ideally,
        // we would only revisit control uses if there is change).
        let input = NodeProperties::get_control_input(node, 0);
        if !self.reduced.get(input) {
            return Reducer::no_change();
        }
        self.update_states(node, self.node_states.get_node(input))
    }

    /// Update the state of {state_owner} to {new_state}.
    pub unsafe fn update_states(
        &self,
        state_owner: Ptr<Node>,
        new_state: ControlPathState<NodeState, NODE_UNIQUENESS>,
    ) -> Reduction
    where
        NodeState: New,
        FunctionalList<NodeState>: Eq,
    {
        // Only signal that the node has {Changed} if its state has changed.
        let reduced_changed = self.reduced.set(state_owner, Ptr::to(&mut true));
        let node_states_changed = self.node_states.set(state_owner, new_state.p());
        if reduced_changed || node_states_changed {
            return Reducer::changed(state_owner);
        }
        Reducer::no_change()
    }

    /// Update the state of {state_owner} to {prev_states}, plus {additional_state}
    /// assigned to {additional_node}. Force the new state in a new block if
    /// {in_new_block}.
    pub unsafe fn update_states_with_additional_node(
        &self,
        state_owner: Ptr<Node>,
        prev_states: ControlPathState<NodeState, NODE_UNIQUENESS>,
        additional_node: Ptr<Node>,
        additional_state: NodeState,
        in_new_block: bool,
    ) -> Reduction
    where
        ControlPathState<NodeState, NODE_UNIQUENESS>: AddStateInNewBlock<NodeState> + AddState<NodeState>,
        NodeState: New,
        FunctionalList<NodeState>: Eq,
    {
        if in_new_block || prev_states.is_empty() {
            <ControlPathState<NodeState, NODE_UNIQUENESS> as AddStateInNewBlock<NodeState>>::add_state_in_new_block(
                &prev_states,
                self.zone,
                additional_node,
                additional_state,
            );
        } else {
            let original = self.node_states.get_node(state_owner);
            <ControlPathState<NodeState, NODE_UNIQUENESS> as AddState<NodeState>>::add_state(
                &prev_states,
                self.zone,
                additional_node,
                additional_state,
                original,
            );
        }
        self.update_states(state_owner, prev_states)
    }
}

impl AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> {
    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>, zone: Ptr<Zone>, graph: Ptr<TFGraph>) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone,
            node_states: NodeAuxData::with_initial_size_2(graph.node_count(), zone),
            reduced: NodeAuxData::with_initial_size(graph.node_count(), zone),
        };
        this.vptr = Ptr::new(rt::table!(ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_BRANCH_CONDITION_VTABLE));
        this
    }
}

impl AdvancedReducerWithControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> {
    #[inline]
    pub unsafe fn new(editor: Ptr<AdvancedReducerEditor>, zone: Ptr<Zone>, graph: Ptr<TFGraph>) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone,
            node_states: NodeAuxData::with_initial_size_2(graph.node_count(), zone),
            reduced: NodeAuxData::with_initial_size(graph.node_count(), zone),
        };
        this.vptr = Ptr::new(rt::table!(ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_NODE_WITH_TYPE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathStateVtable<NodeState, const NODE_UNIQUENESS: u32> {
    pub destroy: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub delete: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub reducer_name: unsafe fn(*const AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>) -> *const i8,
    pub finalize: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub reduce: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>, *mut Node) -> Reduction,
}

pub static ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_BRANCH_CONDITION_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathStateVtable<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AdvancedReducerWithControlPathStateVtable::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> {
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

pub static ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_NODE_WITH_TYPE_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathStateVtable<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AdvancedReducerWithControlPathStateVtable::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> {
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

impl ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> {
    /// Returns the {NodeState} assigned to node, or the default value
    /// {NodeState()} if it is not assigned.
    pub unsafe fn lookup_state(&self, node: Ptr<Node>) -> BranchCondition {
        if NodeUniqueness::UniqueInstance == NodeUniqueness::UniqueInstance {
            return *self.states.get(Ptr::to(&mut pair::<Ptr<Node>, usize>::with_u1_i32(node, 0)));
        }
        let mut depth = self.blocks.size();
        while depth > 0 {
            let state = *self.states.get(Ptr::to(&mut pair::with_u1(node, depth)));
            if state.is_set() {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        BranchCondition::new()
    }

    /// Adds a state in the current code block, or a new block if the block list is
    /// empty.
    pub unsafe fn add_state(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: BranchCondition, hint: Self) {
        let previous_state = self.lookup_state(node);
        if if NodeUniqueness::UniqueInstance == NodeUniqueness::UniqueInstance {
            previous_state.is_set()
        } else {
            previous_state.eq(state.p())
        } {
            return;
        }
        let prev_front = *self.blocks.front();
        if hint.blocks.size() > 0 {
            prev_front.push_front_with_hint(state, zone, *hint.blocks.front());
        } else {
            prev_front.push_front(state, zone);
        }
        self.blocks.drop_front();
        self.blocks.push_front(prev_front, zone);
        self.states.set_pair(pair::with_u1(node, self.depth(self.blocks.size())), state);
    }

    /// Adds a state in a new block.
    pub unsafe fn add_state_in_new_block(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: BranchCondition) {
        let new_block = FunctionalList::<BranchCondition>::new();
        let previous_state = self.lookup_state(node);
        if if NodeUniqueness::UniqueInstance == NodeUniqueness::UniqueInstance {
            !previous_state.is_set()
        } else {
            previous_state.ne(state.p())
        } {
            new_block.push_front(state, zone);
            self.states.set_pair(pair::with_u1(node, self.depth(self.blocks.size().wrapping_add(1))), state);
        }
        self.blocks.push_front(new_block, zone);
    }

    /// Reset this {ControlPathState} to its longest prefix that is common with
    /// {other}.
    pub unsafe fn reset_to_common_ancestor(&self, other: Self) {
        while other.blocks.size() > self.blocks.size() {
            other.blocks.drop_front();
        }
        while self.blocks.size() > other.blocks.size() {
            let range = self.blocks.front();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let state = *begin.deref();
                self.states.set_pair(pair::with_u1(state.node, self.depth(self.blocks.size())), BranchCondition::new());
                begin.inc();
            }
            self.blocks.drop_front();
        }
        while self.blocks.ne(other.blocks) {
            let range = self.blocks.front();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let state = *begin.deref();
                self.states.set_pair(pair::with_u1(state.node, self.depth(self.blocks.size())), BranchCondition::new());
                begin.inc();
            }
            self.blocks.drop_front();
            other.blocks.drop_front();
        }
    }
}

impl ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> {
    pub unsafe fn lookup_state(&self, node: Ptr<Node>) -> NodeWithType {
        if NodeUniqueness::MultipleInstances == NodeUniqueness::UniqueInstance {
            return *self.states.get(Ptr::to(&mut pair::<Ptr<Node>, usize>::with_u1_i32(node, 0)));
        }
        let mut depth = self.blocks.size();
        while depth > 0 {
            let state = *self.states.get(Ptr::to(&mut pair::with_u1(node, depth)));
            if state.is_set() {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        NodeWithType::new()
    }

    pub unsafe fn add_state(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: NodeWithType, hint: Self) {
        let previous_state = self.lookup_state(node);
        if if NodeUniqueness::MultipleInstances == NodeUniqueness::UniqueInstance {
            previous_state.is_set()
        } else {
            previous_state.eq(state.p())
        } {
            return;
        }
        let prev_front = *self.blocks.front();
        if hint.blocks.size() > 0 {
            prev_front.push_front_with_hint(state, zone, *hint.blocks.front());
        } else {
            prev_front.push_front(state, zone);
        }
        self.blocks.drop_front();
        self.blocks.push_front(prev_front, zone);
        self.states.set(pair::with_u1(node, self.depth(self.blocks.size())), state);
    }

    pub unsafe fn add_state_in_new_block(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: NodeWithType) {
        let new_block = FunctionalList::<NodeWithType>::new();
        let previous_state = self.lookup_state(node);
        if if NodeUniqueness::MultipleInstances == NodeUniqueness::UniqueInstance {
            !previous_state.is_set()
        } else {
            previous_state.ne(state.p())
        } {
            new_block.push_front(state, zone);
            self.states.set(pair::with_u1(node, self.depth(self.blocks.size().wrapping_add(1))), state);
        }
        self.blocks.push_front(new_block, zone);
    }

    pub unsafe fn reset_to_common_ancestor(&self, other: Self) {
        while other.blocks.size() > self.blocks.size() {
            other.blocks.drop_front();
        }
        while self.blocks.size() > other.blocks.size() {
            let range = self.blocks.front();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let state = *begin.deref();
                self.states.set(pair::with_u1(state.node, self.depth(self.blocks.size())), NodeWithType::new());
                begin.inc();
            }
            self.blocks.drop_front();
        }
        while self.blocks.ne(other.blocks) {
            let range = self.blocks.front();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let state = *begin.deref();
                self.states.set(pair::with_u1(state.node, self.depth(self.blocks.size())), NodeWithType::new());
                begin.inc();
            }
            self.blocks.drop_front();
            other.blocks.drop_front();
        }
    }
}

rt::forward!(ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> as AddState<BranchCondition>: add_state(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: BranchCondition, hint: Self) = Self::add_state);
rt::forward!(ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> as AddState<NodeWithType>: add_state(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: NodeWithType, hint: Self) = Self::add_state);
rt::forward!(ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> as AddStateInNewBlock<BranchCondition>: add_state_in_new_block(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: BranchCondition) = Self::add_state_in_new_block);
rt::forward!(ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> as AddStateInNewBlock<NodeWithType>: add_state_in_new_block(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: NodeWithType) = Self::add_state_in_new_block);

pub trait AddState<NodeState>: Sized {
    unsafe fn add_state(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: NodeState, hint: Self);
}

pub trait AddStateInNewBlock<NodeState>: Sized {
    unsafe fn add_state_in_new_block(&self, zone: Ptr<Zone>, node: Ptr<Node>, state: NodeState);
}

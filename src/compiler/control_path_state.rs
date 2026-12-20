// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-path-state.h

use crate::lib::functional::LessNode;
use crate::lib::map::__map_value_compare;
use crate::lib::memory::{Construct, allocator_traits, unique_ptr_2};
use crate::lib::tree::{CopyConstructTree, __tree_2, __tree_node, __tree_node_destructor};
use crate::lib::utility::pair;
use crate::opaque::__value_type;
use crate::src::compiler::branch_elimination::{BranchCondition, Eq, IsSet, Ne, New};
use crate::src::compiler::functional_list::{FunctionalList, FunctionalListIterator};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{NodeAuxData, NodeAuxDataBranchCondition, NodeAuxDataNodeWithType};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::persistent_map::{
    Call, PersistentMap, PersistentMapNodePtrPairHashBranchCondition, PersistentMapNodePtrPairHashNodeWithType,
    PersistentMapSetClosure,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;

impl NodeUniqueness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn node_uniqueness(number: u32) -> Self {
        if !matches!(number, 0..=1) {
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
    pub states: PersistentMap<pair<*mut Node, usize>, NodeState>,
}

impl<NodeState: Copy, const NODE_UNIQUENESS: u32> ControlPathState<NodeState, NODE_UNIQUENESS> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self
    where
        NodeState: New,
    {
        Self {
            blocks: FunctionalList::<FunctionalList<NodeState>>::new(),
            states: PersistentMap::<pair<*mut Node, usize>, NodeState>::new(zone, <NodeState as New>::new()),
        }
    }

    #[inline]
    pub unsafe fn is_empty(this: *mut Self) -> bool { (*this).blocks.size() == 0 }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool
    where
        NodeState: Ne,
    {
        (*this).blocks.ne((*other).blocks)
    }

    #[inline]
    pub unsafe fn depth(this: *mut Self, depth_if_multiple_instances: usize) -> usize {
        if NODE_UNIQUENESS == NodeUniqueness::MultipleInstances as u32 { depth_if_multiple_instances } else { 0 }
    }

    /// Returns the {NodeState} assigned to node, or the default value
    /// {NodeState()} if it is not assigned.
    pub unsafe fn lookup_state(this: *const Self, node: *mut Node) -> NodeState
    where
        NodeState: IsSet + New,
    {
        if NODE_UNIQUENESS == NodeUniqueness::UniqueInstance as u32 {
            return *PersistentMap::<pair<*mut Node, usize>, NodeState>::get_node(
                &raw const (*this).states,
                &pair::<*mut Node, usize>::with_u1_i32(node, 0),
            );
        }
        let mut depth = (*this).blocks.size();
        while depth > 0 {
            let mut state = *PersistentMap::<pair<*mut Node, usize>, NodeState>::get_node(
                &raw const (*this).states,
                &pair::<*mut Node, usize>::with_u1(node, depth),
            );
            if <NodeState as IsSet>::is_set(&raw mut state) {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        <NodeState as New>::new()
    }

    /// Adds a state in the current code block, or a new block if the block list is
    /// empty.
    pub unsafe fn add_state(this: *mut Self, zone: *mut Zone, node: *mut Node, state: NodeState, hint: Self)
    where
        unique_ptr_2<
            __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
            >,
        >: rt::Destroy,
        NodeState: IsSet + New + Eq + Ne,
        PersistentMapSetClosure<pair<*mut Node, usize>, NodeState>: Call<NodeState>,
        __tree_2<
            __value_type<pair<*mut Node, usize>, NodeState>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, NodeState>, LessNode>,
            ZoneAllocator<pair<pair<*mut Node, usize>, NodeState>>,
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            >,
        >: CopyConstructTree<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
                (),
            >,
        allocator_traits<
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            >,
        >: Construct<
                *mut ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
                pair<pair<*mut Node, usize>, NodeState>,
                pair<*mut Node, usize>,
                *const NodeState,
                *const pair<*mut Node, usize>,
                *const NodeState,
            > + Construct<
                *mut ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
                pair<pair<*mut Node, usize>, NodeState>,
                pair<*mut Node, usize>,
                *mut NodeState,
                *mut pair<*mut Node, usize>,
                *mut NodeState,
            >,
    {
        let mut previous_state = Self::lookup_state(this, node);
        if if NODE_UNIQUENESS == NodeUniqueness::UniqueInstance as u32 {
            <NodeState as IsSet>::is_set(&raw mut previous_state)
        } else {
            <NodeState as Eq>::eq(&raw const previous_state, &raw const state)
        } {
            return;
        }
        let mut prev_front = *(*this).blocks.front();
        if hint.blocks.size() > 0 {
            FunctionalList::<NodeState>::push_front_with_hint(&raw mut prev_front, state, zone, *hint.blocks.front());
        } else {
            FunctionalList::<NodeState>::push_front(&raw mut prev_front, state, zone);
        }
        FunctionalList::<FunctionalList<NodeState>>::drop_front(&raw mut (*this).blocks);
        FunctionalList::<FunctionalList<NodeState>>::push_front(&raw mut (*this).blocks, prev_front, zone);
        PersistentMap::<pair<*mut Node, usize>, NodeState>::set(
            &raw mut (*this).states,
            pair::<*mut Node, usize>::with_u1(node, Self::depth(this, (*this).blocks.size())),
            state,
        );
    }

    /// Adds a state in a new block.
    pub unsafe fn add_state_in_new_block(this: *mut Self, zone: *mut Zone, node: *mut Node, state: NodeState)
    where
        unique_ptr_2<
            __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
            >,
        >: rt::Destroy,
        NodeState: IsSet + New + Ne,
        PersistentMapSetClosure<pair<*mut Node, usize>, NodeState>: Call<NodeState>,
        __tree_2<
            __value_type<pair<*mut Node, usize>, NodeState>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, NodeState>, LessNode>,
            ZoneAllocator<pair<pair<*mut Node, usize>, NodeState>>,
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            >,
        >: CopyConstructTree<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
                (),
            >,
        allocator_traits<
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            >,
        >: Construct<
                *mut ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
                pair<pair<*mut Node, usize>, NodeState>,
                pair<*mut Node, usize>,
                *const NodeState,
                *const pair<*mut Node, usize>,
                *const NodeState,
            > + Construct<
                *mut ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
                pair<pair<*mut Node, usize>, NodeState>,
                pair<*mut Node, usize>,
                *mut NodeState,
                *mut pair<*mut Node, usize>,
                *mut NodeState,
            >,
    {
        let mut new_block = FunctionalList::<NodeState>::new();
        let mut previous_state = Self::lookup_state(this, node);
        if if NODE_UNIQUENESS == NodeUniqueness::UniqueInstance as u32 {
            !<NodeState as IsSet>::is_set(&raw mut previous_state)
        } else {
            <NodeState as Ne>::ne(&raw const previous_state, &raw const state)
        } {
            FunctionalList::<NodeState>::push_front(&raw mut new_block, state, zone);
            PersistentMap::<pair<*mut Node, usize>, NodeState>::set(
                &raw mut (*this).states,
                pair::<*mut Node, usize>::with_u1(node, Self::depth(this, (*this).blocks.size().wrapping_add(1))),
                state,
            );
        }
        FunctionalList::<FunctionalList<NodeState>>::push_front(&raw mut (*this).blocks, new_block, zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState<NodeState, const NODE_UNIQUENESS: u32> {
    pub base: AdvancedReducer,
    pub zone: *mut Zone,
    /// Maps each control node to the node's current state.
    /// If the information is nullptr, then we have not calculated the information
    /// yet.
    pub node_states: NodeAuxData<ControlPathState<NodeState, NODE_UNIQUENESS>>,
    pub reduced: NodeAuxData<bool>,
}

impl AdvancedReducerWithControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor, zone: *mut Zone, graph: *mut TFGraph) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone,
            node_states: NodeAuxDataBranchCondition::with_initial_size_usize(TFGraph::node_count(graph), zone),
            reduced: NodeAuxData::<bool>::with_initial_size_bool(TFGraph::node_count(graph), zone),
        };
        this.base.base.vptr =
            &raw const ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_BRANCH_CONDITION_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl AdvancedReducerWithControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducerEditor, zone: *mut Zone, graph: *mut TFGraph) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone,
            node_states: NodeAuxDataNodeWithType::with_initial_size_usize(TFGraph::node_count(graph), zone),
            reduced: NodeAuxData::<bool>::with_initial_size_bool(TFGraph::node_count(graph), zone),
        };
        this.base.base.vptr =
            &raw const ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_NODE_WITH_TYPE_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl<NodeState: Copy, const NODE_UNIQUENESS: u32> AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS> {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn get_state(this: *mut Self, node: *mut Node) -> ControlPathState<NodeState, NODE_UNIQUENESS>
    where
        NodeState: New,
    {
        NodeAuxData::<ControlPathState<NodeState, NODE_UNIQUENESS>>::get_node(&raw const (*this).node_states, node)
    }

    #[inline]
    pub unsafe fn is_reduced(this: *mut Self, node: *mut Node) -> bool {
        NodeAuxData::<bool>::get(&raw const (*this).reduced, node)
    }

    pub unsafe fn take_states_from_first_control(this: *mut Self, node: *mut Node) -> Reduction
    where
        NodeState: New + Ne,
    {
        // We just propagate the information from the control input (ideally,
        // we would only revisit control uses if there is change).
        let input = NodeProperties::get_control_input(node, 0);
        if !NodeAuxData::<bool>::get(&raw const (*this).reduced, input) {
            return Reducer::no_change();
        }
        Self::update_states(
            this,
            node,
            NodeAuxData::<ControlPathState<NodeState, NODE_UNIQUENESS>>::get_node(
                &raw const (*this).node_states,
                input,
            ),
        )
    }

    /// Update the state of {state_owner} to {new_state}.
    pub unsafe fn update_states(
        this: *mut Self,
        state_owner: *mut Node,
        new_state: ControlPathState<NodeState, NODE_UNIQUENESS>,
    ) -> Reduction
    where
        NodeState: New + Ne,
    {
        // Only signal that the node has {Changed} if its state has changed.
        let reduced_changed = NodeAuxData::<bool>::set(&raw mut (*this).reduced, state_owner, &true);
        let node_states_changed = NodeAuxData::<ControlPathState<NodeState, NODE_UNIQUENESS>>::set(
            &raw mut (*this).node_states,
            state_owner,
            &raw const new_state,
        );
        if reduced_changed || node_states_changed {
            return Reducer::changed(state_owner);
        }
        Reducer::no_change()
    }

    /// Update the state of {state_owner} to {prev_states}, plus {additional_state}
    /// assigned to {additional_node}. Force the new state in a new block if
    /// {in_new_block}.
    pub unsafe fn update_states_with_additional_node(
        this: *mut Self,
        state_owner: *mut Node,
        mut prev_states: ControlPathState<NodeState, NODE_UNIQUENESS>,
        additional_node: *mut Node,
        additional_state: NodeState,
        in_new_block: bool,
    ) -> Reduction
    where
        unique_ptr_2<
            __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            __tree_node_destructor<
                ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
            >,
        >: rt::Destroy,
        NodeState: IsSet + New + Ne + Eq,
        PersistentMapSetClosure<pair<*mut Node, usize>, NodeState>: Call<NodeState>,
        __tree_2<
            __value_type<pair<*mut Node, usize>, NodeState>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, NodeState>, LessNode>,
            ZoneAllocator<pair<pair<*mut Node, usize>, NodeState>>,
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            >,
        >: CopyConstructTree<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
                (),
            >,
        allocator_traits<
            ZoneAllocator<
                __tree_node<__value_type<pair<*mut Node, usize>, NodeState>, pair<pair<*mut Node, usize>, NodeState>>,
            >,
        >: Construct<
                *mut ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
                pair<pair<*mut Node, usize>, NodeState>,
                pair<*mut Node, usize>,
                *const NodeState,
                *const pair<*mut Node, usize>,
                *const NodeState,
            > + Construct<
                *mut ZoneAllocator<
                    __tree_node<
                        __value_type<pair<*mut Node, usize>, NodeState>,
                        pair<pair<*mut Node, usize>, NodeState>,
                    >,
                >,
                pair<pair<*mut Node, usize>, NodeState>,
                pair<*mut Node, usize>,
                *mut NodeState,
                *mut pair<*mut Node, usize>,
                *mut NodeState,
            >,
    {
        if in_new_block || ControlPathState::<NodeState, NODE_UNIQUENESS>::is_empty(&raw mut prev_states) {
            ControlPathState::<NodeState, NODE_UNIQUENESS>::add_state_in_new_block(
                &raw mut prev_states,
                (*this).zone,
                additional_node,
                additional_state,
            );
        } else {
            let original = NodeAuxData::<ControlPathState<NodeState, NODE_UNIQUENESS>>::get_node(
                &raw const (*this).node_states,
                state_owner,
            );
            ControlPathState::<NodeState, NODE_UNIQUENESS>::add_state(
                &raw mut prev_states,
                (*this).zone,
                additional_node,
                additional_state,
                original,
            );
        }
        Self::update_states(this, state_owner, prev_states)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState_2<NodeState, const NODE_UNIQUENESS: u32> {
    pub destroy: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub delete: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub reducer_name: unsafe fn(*const AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>) -> *const i8,
    pub finalize: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub reduce: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>, *mut Node) -> Reduction,
}

pub static ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_BRANCH_CONDITION_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathState_2<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerWithControlPathState_2::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> {
        destroy:
            AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::destroy,
        delete: |p0| unsafe {
            AdvancedReducerWithControlPathState::<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

pub static ADVANCED_REDUCER_WITH_CONTROL_PATH_STATE_NODE_WITH_TYPE_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathState_2<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerWithControlPathState_2::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> {
        destroy:
            AdvancedReducerWithControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::destroy,
        delete: |p0| unsafe {
            AdvancedReducerWithControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl ControlPathState<BranchCondition, { NodeUniqueness::UniqueInstance as u32 }> {
    /// Reset this {ControlPathState} to its longest prefix that is common with
    /// {other}.
    pub unsafe fn reset_to_common_ancestor(this: *mut Self, mut other: Self) {
        while other.blocks.size() > (*this).blocks.size() {
            FunctionalList::<FunctionalList<BranchCondition>>::drop_front(&raw mut other.blocks);
        }
        while (*this).blocks.size() > other.blocks.size() {
            let range = (*this).blocks.front();
            let mut begin = (*range).begin();
            let end = (*range).end();
            while begin.ne(end) {
                let state = *begin.deref();
                PersistentMapNodePtrPairHashBranchCondition::set(
                    &raw mut (*this).states,
                    pair::<*mut Node, usize>::with_u1(state.node, Self::depth(this, (*this).blocks.size())),
                    BranchCondition::new(),
                );
                FunctionalListIterator::<BranchCondition>::inc(&raw mut begin);
            }
            FunctionalList::<FunctionalList<BranchCondition>>::drop_front(&raw mut (*this).blocks);
        }
        while (*this).blocks.ne(other.blocks) {
            let range = (*this).blocks.front();
            let mut begin = (*range).begin();
            let end = (*range).end();
            while begin.ne(end) {
                let state = *begin.deref();
                PersistentMapNodePtrPairHashBranchCondition::set(
                    &raw mut (*this).states,
                    pair::<*mut Node, usize>::with_u1(state.node, Self::depth(this, (*this).blocks.size())),
                    BranchCondition::new(),
                );
                FunctionalListIterator::<BranchCondition>::inc(&raw mut begin);
            }
            FunctionalList::<FunctionalList<BranchCondition>>::drop_front(&raw mut (*this).blocks);
            FunctionalList::<FunctionalList<BranchCondition>>::drop_front(&raw mut other.blocks);
        }
    }
}

impl ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }> {
    pub unsafe fn reset_to_common_ancestor(this: *mut Self, mut other: Self) {
        while other.blocks.size() > (*this).blocks.size() {
            FunctionalList::<FunctionalList<NodeWithType>>::drop_front(&raw mut other.blocks);
        }
        while (*this).blocks.size() > other.blocks.size() {
            let range = (*this).blocks.front();
            let mut begin = (*range).begin();
            let end = (*range).end();
            while begin.ne(end) {
                let state = *begin.deref();
                PersistentMapNodePtrPairHashNodeWithType::set(
                    &raw mut (*this).states,
                    pair::<*mut Node, usize>::with_u1(state.node, Self::depth(this, (*this).blocks.size())),
                    NodeWithType::new(),
                );
                FunctionalListIterator::<NodeWithType>::inc(&raw mut begin);
            }
            FunctionalList::<FunctionalList<NodeWithType>>::drop_front(&raw mut (*this).blocks);
        }
        while (*this).blocks.ne(other.blocks) {
            let range = (*this).blocks.front();
            let mut begin = (*range).begin();
            let end = (*range).end();
            while begin.ne(end) {
                let state = *begin.deref();
                PersistentMapNodePtrPairHashNodeWithType::set(
                    &raw mut (*this).states,
                    pair::<*mut Node, usize>::with_u1(state.node, Self::depth(this, (*this).blocks.size())),
                    NodeWithType::new(),
                );
                FunctionalListIterator::<NodeWithType>::inc(&raw mut begin);
            }
            FunctionalList::<FunctionalList<NodeWithType>>::drop_front(&raw mut (*this).blocks);
            FunctionalList::<FunctionalList<NodeWithType>>::drop_front(&raw mut other.blocks);
        }
    }
}

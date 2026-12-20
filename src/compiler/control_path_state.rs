// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-path-state.h

use crate::lib::__utility::pair::pair;
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::functional_list::{FunctionalList, FunctionalList_iterator};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{NodeAuxData, NodeAuxData_7969, NodeAuxData_b7bc};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::persistent_map::{
    PersistentMap_71cd, PersistentMap_pair_Node_ptr_usize_NodeWithType, compiler_PersistentMap_7e2e3,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::zone::zone::Zone;

pub type NodeUniqueness = u32;
pub const kUniqueInstance: NodeUniqueness = 0;
pub const kMultipleInstances: NodeUniqueness = 1;

/// Class for tracking information about path state. It is represented as a
/// linked list of {NodeState} blocks, each of which corresponds to a block of
/// code bewteen an IfTrue/IfFalse and a Merge. Each block is in turn represented
/// as a linked list of {NodeState}s.
/// If {node_uniqueness} is {kMultipleInstances}, different states can be
/// assigned to the same node. The most recent state always takes precedence.
/// States still belong to a block and will be removed if the block gets merged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlPathState<NodeState, const NODE_UNIQUENESS: u32> {
    pub blocks_: FunctionalList<FunctionalList<NodeState>>,
    /// This is an auxilliary data structure that provides fast lookups in the
    /// set of states. It should hold at any point that the contents of {blocks_}
    /// and {states_} is the same, which is implemented in
    /// {BlocksAndStatesInvariant}.
    pub states_: compiler_PersistentMap_7e2e3<pair<*mut Node, usize>, NodeState>,
}

impl ControlPathState<BranchCondition, 0> {
    #[inline]
    pub unsafe fn compiler_new_Zone_ptr_beca1(zone: *mut Zone) -> Self {
        Self {
            blocks_: FunctionalList::<FunctionalList<BranchCondition>>::new(),
            states_: PersistentMap_71cd::new(zone, BranchCondition::new()),
        }
    }

    #[inline]
    pub unsafe fn op_ne_ControlPathState_BranchCondition_0_ref(this: *const Self, other: *const Self) -> bool {
        (*this).blocks_.op_ne_FunctionalList_FunctionalList_BranchCondition_ref((*other).blocks_)
    }

    /// Returns the {NodeState} assigned to node, or the default value
    /// {NodeState()} if it is not assigned.
    pub unsafe fn compiler_LookupState_Node_ptr_const_caadc(this: *const Self, node: *mut Node) -> BranchCondition {
        if 0 == kUniqueInstance {
            return *PersistentMap_71cd::Get_pair_Node_ptr_usize_ref(
                &raw const (*this).states_,
                &pair::<*mut Node, usize>::__Cr_new_T_i32_ref_155_2f429(node, 0),
            );
        }
        let mut depth = (*this).blocks_.Size();
        while depth > 0 {
            let mut state = *PersistentMap_71cd::Get_pair_Node_ptr_usize_ref(
                &raw const (*this).states_,
                &pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(node, depth),
            );
            if BranchCondition::IsSet(&raw mut state) {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        BranchCondition::new()
    }

    /// Adds a state in the current code block, or a new block if the block list is
    /// empty.
    pub unsafe fn AddState_BranchCondition(
        this: *mut Self,
        zone: *mut Zone,
        node: *mut Node,
        state: BranchCondition,
        hint: Self,
    ) {
        let mut previous_state = Self::compiler_LookupState_Node_ptr_const_caadc(this, node);
        if if 0 == kUniqueInstance {
            BranchCondition::IsSet(&raw mut previous_state)
        } else {
            BranchCondition::op_eq(&raw const previous_state, &raw const state)
        } {
            return;
        }
        let mut prev_front = *(*this).blocks_.Front();
        if hint.blocks_.Size() > 0 {
            FunctionalList::<BranchCondition>::PushFront_BranchCondition(
                &raw mut prev_front,
                state,
                zone,
                *hint.blocks_.Front(),
            );
        } else {
            FunctionalList::<BranchCondition>::PushFront(&raw mut prev_front, state, zone);
        }
        FunctionalList::<FunctionalList<BranchCondition>>::DropFront(&raw mut (*this).blocks_);
        FunctionalList::<FunctionalList<BranchCondition>>::PushFront(&raw mut (*this).blocks_, prev_front, zone);
        PersistentMap_71cd::Set_pair_Node_ptr_usize_BranchCondition(
            &raw mut (*this).states_,
            pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(node, Self::depth(this, (*this).blocks_.Size())),
            state,
        );
    }

    /// Adds a state in a new block.
    pub unsafe fn AddStateInNewBlock_BranchCondition(
        this: *mut Self,
        zone: *mut Zone,
        node: *mut Node,
        state: BranchCondition,
    ) {
        let mut new_block = FunctionalList::<BranchCondition>::new();
        let mut previous_state = Self::compiler_LookupState_Node_ptr_const_caadc(this, node);
        if if 0 == kUniqueInstance {
            !BranchCondition::IsSet(&raw mut previous_state)
        } else {
            BranchCondition::op_ne(&raw const previous_state, &raw const state)
        } {
            FunctionalList::<BranchCondition>::PushFront(&raw mut new_block, state, zone);
            PersistentMap_71cd::Set_pair_Node_ptr_usize_BranchCondition(
                &raw mut (*this).states_,
                pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(
                    node,
                    Self::depth(this, (*this).blocks_.Size().wrapping_add(1)),
                ),
                state,
            );
        }
        FunctionalList::<FunctionalList<BranchCondition>>::PushFront(&raw mut (*this).blocks_, new_block, zone);
    }

    /// Reset this {ControlPathState} to its longest prefix that is common with
    /// {other}.
    pub unsafe fn ResetToCommonAncestor_ControlPathState_BranchCondition_0(this: *mut Self, mut other: Self) {
        while other.blocks_.Size() > (*this).blocks_.Size() {
            FunctionalList::<FunctionalList<BranchCondition>>::DropFront(&raw mut other.blocks_);
        }
        while (*this).blocks_.Size() > other.blocks_.Size() {
            let range_1 = (*this).blocks_.Front();
            let mut begin_1 = (*range_1).begin();
            let end_1 = (*range_1).end();
            while begin_1.op_ne(end_1) {
                let state = *begin_1.op_deref();
                PersistentMap_71cd::Set_pair_Node_ptr_usize_BranchCondition(
                    &raw mut (*this).states_,
                    pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    BranchCondition::new(),
                );
                FunctionalList_iterator::<BranchCondition>::op_inc(&raw mut begin_1);
            }
            FunctionalList::<FunctionalList<BranchCondition>>::DropFront(&raw mut (*this).blocks_);
        }
        while (*this).blocks_.op_ne_FunctionalList_FunctionalList_BranchCondition_ref(other.blocks_) {
            let range_2 = (*this).blocks_.Front();
            let mut begin_2 = (*range_2).begin();
            let end_2 = (*range_2).end();
            while begin_2.op_ne(end_2) {
                let state = *begin_2.op_deref();
                PersistentMap_71cd::Set_pair_Node_ptr_usize_BranchCondition(
                    &raw mut (*this).states_,
                    pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    BranchCondition::new(),
                );
                FunctionalList_iterator::<BranchCondition>::op_inc(&raw mut begin_2);
            }
            FunctionalList::<FunctionalList<BranchCondition>>::DropFront(&raw mut (*this).blocks_);
            FunctionalList::<FunctionalList<BranchCondition>>::DropFront(&raw mut other.blocks_);
        }
    }
}

impl ControlPathState<NodeWithType, 1> {
    #[inline]
    pub unsafe fn compiler_new_Zone_ptr_24ff7(zone: *mut Zone) -> Self {
        Self {
            blocks_: FunctionalList::<FunctionalList<NodeWithType>>::new(),
            states_: PersistentMap_pair_Node_ptr_usize_NodeWithType::new(zone, NodeWithType::new()),
        }
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool {
        (*this).blocks_.op_ne_FunctionalList_FunctionalList_NodeWithType_ref((*other).blocks_)
    }

    pub unsafe fn compiler_LookupState_Node_ptr_const_09330(this: *const Self, node: *mut Node) -> NodeWithType {
        if 1 == kUniqueInstance {
            return *PersistentMap_pair_Node_ptr_usize_NodeWithType::Get_pair_Node_ptr_usize_ref(
                &raw const (*this).states_,
                &pair::<*mut Node, usize>::__Cr_new_T_i32_ref_155_2f429(node, 0),
            );
        }
        let mut depth = (*this).blocks_.Size();
        while depth > 0 {
            let mut state = *PersistentMap_pair_Node_ptr_usize_NodeWithType::Get_pair_Node_ptr_usize_ref(
                &raw const (*this).states_,
                &pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(node, depth),
            );
            if NodeWithType::IsSet(&raw mut state) {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        NodeWithType::new()
    }

    pub unsafe fn AddState(this: *mut Self, zone: *mut Zone, node: *mut Node, state: NodeWithType, hint: Self) {
        let mut previous_state = Self::compiler_LookupState_Node_ptr_const_09330(this, node);
        if if 1 == kUniqueInstance {
            NodeWithType::IsSet(&raw mut previous_state)
        } else {
            NodeWithType::op_eq(&raw const previous_state, &raw const state)
        } {
            return;
        }
        let mut prev_front = *(*this).blocks_.Front();
        if hint.blocks_.Size() > 0 {
            FunctionalList::<NodeWithType>::PushFront_NodeWithType(
                &raw mut prev_front,
                state,
                zone,
                *hint.blocks_.Front(),
            );
        } else {
            FunctionalList::<NodeWithType>::PushFront(&raw mut prev_front, state, zone);
        }
        FunctionalList::<FunctionalList<NodeWithType>>::DropFront(&raw mut (*this).blocks_);
        FunctionalList::<FunctionalList<NodeWithType>>::PushFront(&raw mut (*this).blocks_, prev_front, zone);
        PersistentMap_pair_Node_ptr_usize_NodeWithType::Set_pair_Node_ptr_usize_NodeWithType(
            &raw mut (*this).states_,
            pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(node, Self::depth(this, (*this).blocks_.Size())),
            state,
        );
    }

    pub unsafe fn AddStateInNewBlock(this: *mut Self, zone: *mut Zone, node: *mut Node, state: NodeWithType) {
        let mut new_block = FunctionalList::<NodeWithType>::new();
        let mut previous_state = Self::compiler_LookupState_Node_ptr_const_09330(this, node);
        if if 1 == kUniqueInstance {
            !NodeWithType::IsSet(&raw mut previous_state)
        } else {
            NodeWithType::op_ne(&raw const previous_state, &raw const state)
        } {
            FunctionalList::<NodeWithType>::PushFront(&raw mut new_block, state, zone);
            PersistentMap_pair_Node_ptr_usize_NodeWithType::Set_pair_Node_ptr_usize_NodeWithType(
                &raw mut (*this).states_,
                pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(
                    node,
                    Self::depth(this, (*this).blocks_.Size().wrapping_add(1)),
                ),
                state,
            );
        }
        FunctionalList::<FunctionalList<NodeWithType>>::PushFront(&raw mut (*this).blocks_, new_block, zone);
    }

    pub unsafe fn ResetToCommonAncestor(this: *mut Self, mut other: Self) {
        while other.blocks_.Size() > (*this).blocks_.Size() {
            FunctionalList::<FunctionalList<NodeWithType>>::DropFront(&raw mut other.blocks_);
        }
        while (*this).blocks_.Size() > other.blocks_.Size() {
            let range_1 = (*this).blocks_.Front();
            let mut begin_1 = (*range_1).begin();
            let end_1 = (*range_1).end();
            while begin_1.op_ne(end_1) {
                let state = *begin_1.op_deref();
                PersistentMap_pair_Node_ptr_usize_NodeWithType::Set_pair_Node_ptr_usize_NodeWithType(
                    &raw mut (*this).states_,
                    pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    NodeWithType::new(),
                );
                FunctionalList_iterator::<NodeWithType>::op_inc(&raw mut begin_1);
            }
            FunctionalList::<FunctionalList<NodeWithType>>::DropFront(&raw mut (*this).blocks_);
        }
        while (*this).blocks_.op_ne_FunctionalList_FunctionalList_NodeWithType_ref(other.blocks_) {
            let range_2 = (*this).blocks_.Front();
            let mut begin_2 = (*range_2).begin();
            let end_2 = (*range_2).end();
            while begin_2.op_ne(end_2) {
                let state = *begin_2.op_deref();
                PersistentMap_pair_Node_ptr_usize_NodeWithType::Set_pair_Node_ptr_usize_NodeWithType(
                    &raw mut (*this).states_,
                    pair::<*mut Node, usize>::__Cr_new_T_T_155_a811d(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    NodeWithType::new(),
                );
                FunctionalList_iterator::<NodeWithType>::op_inc(&raw mut begin_2);
            }
            FunctionalList::<FunctionalList<NodeWithType>>::DropFront(&raw mut (*this).blocks_);
            FunctionalList::<FunctionalList<NodeWithType>>::DropFront(&raw mut other.blocks_);
        }
    }
}

impl<NodeState: Copy, const NODE_UNIQUENESS: u32> ControlPathState<NodeState, NODE_UNIQUENESS> {
    #[inline]
    pub unsafe fn IsEmpty(this: *mut Self) -> bool { (*this).blocks_.Size() == 0 }

    #[inline]
    pub unsafe fn depth(this: *mut Self, depth_if_multiple_instances: usize) -> usize {
        if NODE_UNIQUENESS == kMultipleInstances { depth_if_multiple_instances } else { 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState<NodeState, const NODE_UNIQUENESS: u32> {
    pub base: AdvancedReducer,
    pub zone_: *mut Zone,
    /// Maps each control node to the node's current state.
    /// If the information is nullptr, then we have not calculated the information
    /// yet.
    pub node_states_: NodeAuxData<ControlPathState<NodeState, NODE_UNIQUENESS>>,
    pub reduced_: NodeAuxData<bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState_vtable<NodeState, const NODE_UNIQUENESS: u32> {
    pub destroy: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub delete: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub reducer_name: unsafe fn(*const AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>) -> *const i8,
    pub Finalize: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>),
    pub Reduce: unsafe fn(*mut AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS>, *mut Node) -> Reduction,
}

pub static AdvancedReducerWithControlPathState_BranchCondition_0_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathState_vtable<BranchCondition, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerWithControlPathState_vtable::<BranchCondition, 0> {
        destroy: AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_dtor_69731,
        delete: |p0| unsafe {
            AdvancedReducerWithControlPathState::<BranchCondition, 0>::compiler_dtor_69731(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl AdvancedReducerWithControlPathState<BranchCondition, 0> {
    #[inline]
    pub unsafe fn compiler_dtor_69731(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn compiler_new_Editor_ptr_Zone_ptr_TFGraph_ptr_00636(
        editor: *mut AdvancedReducer_Editor,
        zone: *mut Zone,
        graph: *mut TFGraph,
    ) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone_: zone,
            node_states_: NodeAuxData_b7bc::compiler_new_usize_Zone_ptr_87a04(TFGraph::NodeCount(graph), zone),
            reduced_: NodeAuxData::<bool>::compiler_new_usize_Zone_ptr_b5fa9(TFGraph::NodeCount(graph), zone),
        };
        this.base.base.vptr =
            &raw const AdvancedReducerWithControlPathState_BranchCondition_0_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn compiler_GetState_Node_ptr_21eaa(
        this: *mut Self,
        node: *mut Node,
    ) -> ControlPathState<BranchCondition, 0> {
        NodeAuxData_b7bc::compiler_Get_Node_ptr_const_b38ea(&raw const (*this).node_states_, node)
    }

    pub unsafe fn compiler_TakeStatesFromFirstControl_Node_ptr_7c317(this: *mut Self, node: *mut Node) -> Reduction {
        // We just propagate the information from the control input (ideally,
        // we would only revisit control uses if there is change).
        let input = NodeProperties::GetControlInput(node, 0);
        if !NodeAuxData::<bool>::compiler_Get_Node_ptr_const_9407c(&raw const (*this).reduced_, input) {
            return Reducer::NoChange();
        }
        Self::UpdateStates_Node_ptr_ControlPathState_BranchCondition_0(
            this,
            node,
            NodeAuxData_b7bc::compiler_Get_Node_ptr_const_b38ea(&raw const (*this).node_states_, input),
        )
    }

    /// Update the state of {state_owner} to {new_state}.
    pub unsafe fn UpdateStates_Node_ptr_ControlPathState_BranchCondition_0(
        this: *mut Self,
        state_owner: *mut Node,
        new_state: ControlPathState<BranchCondition, 0>,
    ) -> Reduction {
        // Only signal that the node has {Changed} if its state has changed.
        let reduced_changed = NodeAuxData::<bool>::Set_Node_ptr_bool_ref(&raw mut (*this).reduced_, state_owner, &true);
        let node_states_changed = NodeAuxData_b7bc::Set_Node_ptr_ControlPathState_BranchCondition_0_ref(
            &raw mut (*this).node_states_,
            state_owner,
            &raw const new_state,
        );
        if reduced_changed || node_states_changed {
            return Reducer::Changed(state_owner);
        }
        Reducer::NoChange()
    }

    /// Update the state of {state_owner} to {prev_states}, plus {additional_state}
    /// assigned to {additional_node}. Force the new state in a new block if
    /// {in_new_block}.
    pub unsafe fn UpdateStates_Node_ptr_ControlPathState_BranchCondition_0_Nod(
        this: *mut Self,
        state_owner: *mut Node,
        mut prev_states: ControlPathState<BranchCondition, 0>,
        additional_node: *mut Node,
        additional_state: BranchCondition,
        in_new_block: bool,
    ) -> Reduction {
        if in_new_block || ControlPathState::<BranchCondition, 0>::IsEmpty(&raw mut prev_states) {
            ControlPathState::<BranchCondition, 0>::AddStateInNewBlock_BranchCondition(
                &raw mut prev_states,
                (*this).zone_,
                additional_node,
                additional_state,
            );
        } else {
            let original =
                NodeAuxData_b7bc::compiler_Get_Node_ptr_const_b38ea(&raw const (*this).node_states_, state_owner);
            ControlPathState::<BranchCondition, 0>::AddState_BranchCondition(
                &raw mut prev_states,
                (*this).zone_,
                additional_node,
                additional_state,
                original,
            );
        }
        Self::UpdateStates_Node_ptr_ControlPathState_BranchCondition_0(this, state_owner, prev_states)
    }
}

pub static AdvancedReducerWithControlPathState_NodeWithType_1_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathState_vtable<NodeWithType, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerWithControlPathState_vtable::<NodeWithType, 1> {
        destroy: AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_dtor_538ce,
        delete: |p0| unsafe {
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_dtor_538ce(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl AdvancedReducerWithControlPathState<NodeWithType, 1> {
    #[inline]
    pub unsafe fn compiler_dtor_538ce(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn compiler_new_Editor_ptr_Zone_ptr_TFGraph_ptr_b2eb5(
        editor: *mut AdvancedReducer_Editor,
        zone: *mut Zone,
        graph: *mut TFGraph,
    ) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone_: zone,
            node_states_: NodeAuxData_7969::compiler_new_usize_Zone_ptr_61810(TFGraph::NodeCount(graph), zone),
            reduced_: NodeAuxData::<bool>::compiler_new_usize_Zone_ptr_b5fa9(TFGraph::NodeCount(graph), zone),
        };
        this.base.base.vptr =
            &raw const AdvancedReducerWithControlPathState_NodeWithType_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn compiler_GetState_Node_ptr_75219(
        this: *mut Self,
        node: *mut Node,
    ) -> ControlPathState<NodeWithType, 1> {
        NodeAuxData_7969::compiler_Get_Node_ptr_const_6ef38(&raw const (*this).node_states_, node)
    }

    pub unsafe fn compiler_TakeStatesFromFirstControl_Node_ptr_d657b(this: *mut Self, node: *mut Node) -> Reduction {
        // We just propagate the information from the control input (ideally,
        // we would only revisit control uses if there is change).
        let input = NodeProperties::GetControlInput(node, 0);
        if !NodeAuxData::<bool>::compiler_Get_Node_ptr_const_9407c(&raw const (*this).reduced_, input) {
            return Reducer::NoChange();
        }
        Self::UpdateStates(
            this,
            node,
            NodeAuxData_7969::compiler_Get_Node_ptr_const_6ef38(&raw const (*this).node_states_, input),
        )
    }

    pub unsafe fn UpdateStates(
        this: *mut Self,
        state_owner: *mut Node,
        new_state: ControlPathState<NodeWithType, 1>,
    ) -> Reduction {
        // Only signal that the node has {Changed} if its state has changed.
        let reduced_changed = NodeAuxData::<bool>::Set_Node_ptr_bool_ref(&raw mut (*this).reduced_, state_owner, &true);
        let node_states_changed = NodeAuxData_7969::Set_Node_ptr_ControlPathState_NodeWithType_1_ref(
            &raw mut (*this).node_states_,
            state_owner,
            &raw const new_state,
        );
        if reduced_changed || node_states_changed {
            return Reducer::Changed(state_owner);
        }
        Reducer::NoChange()
    }

    pub unsafe fn UpdateStates_Node_ptr(
        this: *mut Self,
        state_owner: *mut Node,
        mut prev_states: ControlPathState<NodeWithType, 1>,
        additional_node: *mut Node,
        additional_state: NodeWithType,
        in_new_block: bool,
    ) -> Reduction {
        if in_new_block || ControlPathState::<NodeWithType, 1>::IsEmpty(&raw mut prev_states) {
            ControlPathState::<NodeWithType, 1>::AddStateInNewBlock(
                &raw mut prev_states,
                (*this).zone_,
                additional_node,
                additional_state,
            );
        } else {
            let original =
                NodeAuxData_7969::compiler_Get_Node_ptr_const_6ef38(&raw const (*this).node_states_, state_owner);
            ControlPathState::<NodeWithType, 1>::AddState(
                &raw mut prev_states,
                (*this).zone_,
                additional_node,
                additional_state,
                original,
            );
        }
        Self::UpdateStates(this, state_owner, prev_states)
    }
}

impl<NodeState: Copy, const NODE_UNIQUENESS: u32> AdvancedReducerWithControlPathState<NodeState, NODE_UNIQUENESS> {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn IsReduced(this: *mut Self, node: *mut Node) -> bool {
        NodeAuxData::<bool>::compiler_Get_Node_ptr_const_9407c(&raw const (*this).reduced_, node)
    }
}

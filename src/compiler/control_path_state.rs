// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/control-path-state.h

use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::functional_list::{
    FunctionalList_BranchCondition, FunctionalList_BranchCondition_iterator,
    FunctionalList_FunctionalList_BranchCondition, FunctionalList_FunctionalList_NodeWithType,
    FunctionalList_NodeWithType, FunctionalList_NodeWithType_iterator,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::{NodeAuxData_7969, NodeAuxData_b7bc, NodeAuxData_bool_DefaultConstruct_bool};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::persistent_map::{PersistentMap_71cd, PersistentMap_pair_Node_ptr_usize_NodeWithType};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::copies::lib::__utility::pair::pair_Node_ptr_usize;
use crate::src::zone::zone::Zone;

pub type NodeUniqueness = u32;
pub const kUniqueInstance: NodeUniqueness = 0;
pub const kMultipleInstances: NodeUniqueness = 1;

// Class for tracking information about path state. It is represented as a
// linked list of {NodeState} blocks, each of which corresponds to a block of
// code bewteen an IfTrue/IfFalse and a Merge. Each block is in turn represented
// as a linked list of {NodeState}s.
// If {node_uniqueness} is {kMultipleInstances}, different states can be
// assigned to the same node. The most recent state always takes precedence.
// States still belong to a block and will be removed if the block gets merged.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlPathState_BranchCondition_0 {
    pub blocks_: FunctionalList_FunctionalList_BranchCondition,
    // This is an auxilliary data structure that provides fast lookups in the
    // set of states. It should hold at any point that the contents of {blocks_}
    // and {states_} is the same, which is implemented in
    // {BlocksAndStatesInvariant}.
    pub states_: PersistentMap_71cd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlPathState_NodeWithType_1 {
    pub blocks_: FunctionalList_FunctionalList_NodeWithType,
    // This is an auxilliary data structure that provides fast lookups in the
    // set of states. It should hold at any point that the contents of {blocks_}
    // and {states_} is the same, which is implemented in
    // {BlocksAndStatesInvariant}.
    pub states_: PersistentMap_pair_Node_ptr_usize_NodeWithType,
}

impl ControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            blocks_: FunctionalList_FunctionalList_BranchCondition::new(),
            states_: PersistentMap_71cd::new(zone, BranchCondition::new()),
        }
    }
}

impl ControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            blocks_: FunctionalList_FunctionalList_NodeWithType::new(),
            states_: PersistentMap_pair_Node_ptr_usize_NodeWithType::new(zone, NodeWithType::new()),
        }
    }
}

impl ControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn IsEmpty(this: *mut Self) -> bool { (*this).blocks_.Size() == 0 }
}

impl ControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn IsEmpty(this: *mut Self) -> bool { (*this).blocks_.Size() == 0 }
}

impl ControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { (*this).blocks_.op_ne((*other).blocks_) }
}

impl ControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { (*this).blocks_.op_ne((*other).blocks_) }
}

impl ControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn depth(this: *mut Self, depth_if_multiple_instances: usize) -> usize {
        if 0 == kMultipleInstances as i32 { depth_if_multiple_instances } else { 0 }
    }
}

impl ControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn depth(this: *mut Self, depth_if_multiple_instances: usize) -> usize {
        if 1 == kMultipleInstances as i32 { depth_if_multiple_instances } else { 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState_BranchCondition_0 {
    pub base: AdvancedReducer,
    pub zone_: *mut Zone,
    // Maps each control node to the node's current state.
    // If the information is nullptr, then we have not calculated the information
    // yet.
    pub node_states_: NodeAuxData_b7bc,
    pub reduced_: NodeAuxData_bool_DefaultConstruct_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState_BranchCondition_0_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerWithControlPathState_BranchCondition_0),
    pub delete: unsafe fn(*mut AdvancedReducerWithControlPathState_BranchCondition_0),
    pub reducer_name: unsafe fn(*const AdvancedReducerWithControlPathState_BranchCondition_0) -> *const i8,
    pub Finalize: unsafe fn(*mut AdvancedReducerWithControlPathState_BranchCondition_0),
    pub Reduce: unsafe fn(*mut AdvancedReducerWithControlPathState_BranchCondition_0, *mut Node) -> Reduction,
}

pub static AdvancedReducerWithControlPathState_BranchCondition_0_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathState_BranchCondition_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerWithControlPathState_BranchCondition_0_vtable {
        destroy: AdvancedReducerWithControlPathState_BranchCondition_0::dtor,
        delete: |p0| unsafe {
            AdvancedReducerWithControlPathState_BranchCondition_0::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState_NodeWithType_1 {
    pub base: AdvancedReducer,
    pub zone_: *mut Zone,
    // Maps each control node to the node's current state.
    // If the information is nullptr, then we have not calculated the information
    // yet.
    pub node_states_: NodeAuxData_7969,
    pub reduced_: NodeAuxData_bool_DefaultConstruct_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdvancedReducerWithControlPathState_NodeWithType_1_vtable {
    pub destroy: unsafe fn(*mut AdvancedReducerWithControlPathState_NodeWithType_1),
    pub delete: unsafe fn(*mut AdvancedReducerWithControlPathState_NodeWithType_1),
    pub reducer_name: unsafe fn(*const AdvancedReducerWithControlPathState_NodeWithType_1) -> *const i8,
    pub Finalize: unsafe fn(*mut AdvancedReducerWithControlPathState_NodeWithType_1),
    pub Reduce: unsafe fn(*mut AdvancedReducerWithControlPathState_NodeWithType_1, *mut Node) -> Reduction,
}

pub static AdvancedReducerWithControlPathState_NodeWithType_1_VTABLE: rt::Const<(
    rt::VTable<AdvancedReducerWithControlPathState_NodeWithType_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AdvancedReducerWithControlPathState_NodeWithType_1_vtable {
        destroy: AdvancedReducerWithControlPathState_NodeWithType_1::dtor,
        delete: |p0| unsafe {
            AdvancedReducerWithControlPathState_NodeWithType_1::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: |p0| rt::pure_virtual(),
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor, zone: *mut Zone, graph: *mut TFGraph) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone_: zone,
            node_states_: NodeAuxData_b7bc::new(TFGraph::NodeCount(graph), zone),
            reduced_: NodeAuxData_bool_DefaultConstruct_bool::new(TFGraph::NodeCount(graph), zone),
        };
        this.base.base.vptr =
            &raw const AdvancedReducerWithControlPathState_BranchCondition_0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn new(editor: *mut AdvancedReducer_Editor, zone: *mut Zone, graph: *mut TFGraph) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            zone_: zone,
            node_states_: NodeAuxData_7969::new(TFGraph::NodeCount(graph), zone),
            reduced_: NodeAuxData_bool_DefaultConstruct_bool::new(TFGraph::NodeCount(graph), zone),
        };
        this.base.base.vptr =
            &raw const AdvancedReducerWithControlPathState_NodeWithType_1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn GetState(this: *mut Self, node: *mut Node) -> ControlPathState_BranchCondition_0 {
        NodeAuxData_b7bc::Get_Node_ptr(&raw const (*this).node_states_, node)
    }
}

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn GetState(this: *mut Self, node: *mut Node) -> ControlPathState_NodeWithType_1 {
        NodeAuxData_7969::Get_Node_ptr(&raw const (*this).node_states_, node)
    }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    #[inline]
    pub unsafe fn IsReduced(this: *mut Self, node: *mut Node) -> bool {
        NodeAuxData_bool_DefaultConstruct_bool::Get_Node_ptr(&raw const (*this).reduced_, node)
    }
}

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    #[inline]
    pub unsafe fn IsReduced(this: *mut Self, node: *mut Node) -> bool {
        NodeAuxData_bool_DefaultConstruct_bool::Get_Node_ptr(&raw const (*this).reduced_, node)
    }
}

impl ControlPathState_BranchCondition_0 {
    pub unsafe fn LookupState(this: *const Self, node: *mut Node) -> BranchCondition {
        if 0 == kUniqueInstance as i32 {
            return *PersistentMap_71cd::Get(
                &raw const (*this).states_,
                &pair_Node_ptr_usize::new_Node_ptr_ref_i32_0(node, 0),
            );
        }
        let mut depth: usize = (*this).blocks_.Size();
        while depth > 0 {
            let mut state = *PersistentMap_71cd::Get(
                &raw const (*this).states_,
                &pair_Node_ptr_usize::new_Node_ptr_ref_usize_ref_0(node, depth),
            );
            if BranchCondition::IsSet(&raw mut state) {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        BranchCondition::new()
    }
}

impl ControlPathState_NodeWithType_1 {
    pub unsafe fn LookupState(this: *const Self, node: *mut Node) -> NodeWithType {
        if 1 == kUniqueInstance as i32 {
            return *PersistentMap_pair_Node_ptr_usize_NodeWithType::Get(
                &raw const (*this).states_,
                &pair_Node_ptr_usize::new_Node_ptr_ref_i32_0(node, 0),
            );
        }
        let mut depth: usize = (*this).blocks_.Size();
        while depth > 0 {
            let mut state = *PersistentMap_pair_Node_ptr_usize_NodeWithType::Get(
                &raw const (*this).states_,
                &pair_Node_ptr_usize::new_Node_ptr_ref_usize_ref_0(node, depth),
            );
            if NodeWithType::IsSet(&raw mut state) {
                return state;
            }
            depth = depth.wrapping_sub(1);
        }
        NodeWithType::new()
    }
}

impl ControlPathState_BranchCondition_0 {
    pub unsafe fn AddState(this: *mut Self, zone: *mut Zone, node: *mut Node, state: BranchCondition, hint: Self) {
        let mut previous_state = Self::LookupState(this, node);
        if if 0 == kUniqueInstance as i32 {
            BranchCondition::IsSet(&raw mut previous_state)
        } else {
            BranchCondition::op_eq(&raw const previous_state, &raw const state)
        } {
            return;
        }
        let mut prev_front = *(*this).blocks_.Front();
        if hint.blocks_.Size() > 0 {
            FunctionalList_BranchCondition::PushFront_FunctionalList_BranchCondition(
                &raw mut prev_front,
                state,
                zone,
                *hint.blocks_.Front(),
            );
        } else {
            FunctionalList_BranchCondition::PushFront(&raw mut prev_front, state, zone);
        }
        FunctionalList_FunctionalList_BranchCondition::DropFront(&raw mut (*this).blocks_);
        FunctionalList_FunctionalList_BranchCondition::PushFront(&raw mut (*this).blocks_, prev_front, zone);
        PersistentMap_71cd::Set(
            &raw mut (*this).states_,
            pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(node, Self::depth(this, (*this).blocks_.Size())),
            state,
        );
    }
}

impl ControlPathState_NodeWithType_1 {
    pub unsafe fn AddState(this: *mut Self, zone: *mut Zone, node: *mut Node, state: NodeWithType, hint: Self) {
        let mut previous_state = Self::LookupState(this, node);
        if if 1 == kUniqueInstance as i32 {
            NodeWithType::IsSet(&raw mut previous_state)
        } else {
            NodeWithType::op_eq(&raw const previous_state, &raw const state)
        } {
            return;
        }
        let mut prev_front = *(*this).blocks_.Front();
        if hint.blocks_.Size() > 0 {
            FunctionalList_NodeWithType::PushFront_FunctionalList_NodeWithType(
                &raw mut prev_front,
                state,
                zone,
                *hint.blocks_.Front(),
            );
        } else {
            FunctionalList_NodeWithType::PushFront(&raw mut prev_front, state, zone);
        }
        FunctionalList_FunctionalList_NodeWithType::DropFront(&raw mut (*this).blocks_);
        FunctionalList_FunctionalList_NodeWithType::PushFront(&raw mut (*this).blocks_, prev_front, zone);
        PersistentMap_pair_Node_ptr_usize_NodeWithType::Set(
            &raw mut (*this).states_,
            pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(node, Self::depth(this, (*this).blocks_.Size())),
            state,
        );
    }
}

impl ControlPathState_BranchCondition_0 {
    pub unsafe fn AddStateInNewBlock(this: *mut Self, zone: *mut Zone, node: *mut Node, state: BranchCondition) {
        let mut new_block = FunctionalList_BranchCondition::new();
        let mut previous_state = Self::LookupState(this, node);
        if if 0 == kUniqueInstance as i32 {
            !BranchCondition::IsSet(&raw mut previous_state)
        } else {
            BranchCondition::op_ne(&raw const previous_state, &raw const state)
        } {
            FunctionalList_BranchCondition::PushFront(&raw mut new_block, state, zone);
            PersistentMap_71cd::Set(
                &raw mut (*this).states_,
                pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(
                    node,
                    Self::depth(this, (*this).blocks_.Size().wrapping_add(1)),
                ),
                state,
            );
        }
        FunctionalList_FunctionalList_BranchCondition::PushFront(&raw mut (*this).blocks_, new_block, zone);
    }
}

impl ControlPathState_NodeWithType_1 {
    pub unsafe fn AddStateInNewBlock(this: *mut Self, zone: *mut Zone, node: *mut Node, state: NodeWithType) {
        let mut new_block = FunctionalList_NodeWithType::new();
        let mut previous_state = Self::LookupState(this, node);
        if if 1 == kUniqueInstance as i32 {
            !NodeWithType::IsSet(&raw mut previous_state)
        } else {
            NodeWithType::op_ne(&raw const previous_state, &raw const state)
        } {
            FunctionalList_NodeWithType::PushFront(&raw mut new_block, state, zone);
            PersistentMap_pair_Node_ptr_usize_NodeWithType::Set(
                &raw mut (*this).states_,
                pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(
                    node,
                    Self::depth(this, (*this).blocks_.Size().wrapping_add(1)),
                ),
                state,
            );
        }
        FunctionalList_FunctionalList_NodeWithType::PushFront(&raw mut (*this).blocks_, new_block, zone);
    }
}

impl ControlPathState_BranchCondition_0 {
    pub unsafe fn ResetToCommonAncestor(this: *mut Self, mut other: Self) {
        while other.blocks_.Size() > (*this).blocks_.Size() {
            FunctionalList_FunctionalList_BranchCondition::DropFront(&raw mut other.blocks_);
        }
        while (*this).blocks_.Size() > other.blocks_.Size() {
            let range_1: *const FunctionalList_BranchCondition = (*this).blocks_.Front();
            let mut begin_1: FunctionalList_BranchCondition_iterator = (*range_1).begin();
            let end_1: FunctionalList_BranchCondition_iterator = (*range_1).end();
            while begin_1.op_ne(end_1) {
                let state = *begin_1.op_deref();
                PersistentMap_71cd::Set(
                    &raw mut (*this).states_,
                    pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    BranchCondition::new(),
                );
                FunctionalList_BranchCondition_iterator::op_inc(&raw mut begin_1);
            }
            FunctionalList_FunctionalList_BranchCondition::DropFront(&raw mut (*this).blocks_);
        }
        while (*this).blocks_.op_ne(other.blocks_) {
            let range_2: *const FunctionalList_BranchCondition = (*this).blocks_.Front();
            let mut begin_2: FunctionalList_BranchCondition_iterator = (*range_2).begin();
            let end_2: FunctionalList_BranchCondition_iterator = (*range_2).end();
            while begin_2.op_ne(end_2) {
                let state = *begin_2.op_deref();
                PersistentMap_71cd::Set(
                    &raw mut (*this).states_,
                    pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    BranchCondition::new(),
                );
                FunctionalList_BranchCondition_iterator::op_inc(&raw mut begin_2);
            }
            FunctionalList_FunctionalList_BranchCondition::DropFront(&raw mut (*this).blocks_);
            FunctionalList_FunctionalList_BranchCondition::DropFront(&raw mut other.blocks_);
        }
    }
}

impl ControlPathState_NodeWithType_1 {
    pub unsafe fn ResetToCommonAncestor(this: *mut Self, mut other: Self) {
        while other.blocks_.Size() > (*this).blocks_.Size() {
            FunctionalList_FunctionalList_NodeWithType::DropFront(&raw mut other.blocks_);
        }
        while (*this).blocks_.Size() > other.blocks_.Size() {
            let range_1: *const FunctionalList_NodeWithType = (*this).blocks_.Front();
            let mut begin_1: FunctionalList_NodeWithType_iterator = (*range_1).begin();
            let end_1: FunctionalList_NodeWithType_iterator = (*range_1).end();
            while begin_1.op_ne(end_1) {
                let state = *begin_1.op_deref();
                PersistentMap_pair_Node_ptr_usize_NodeWithType::Set(
                    &raw mut (*this).states_,
                    pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    NodeWithType::new(),
                );
                FunctionalList_NodeWithType_iterator::op_inc(&raw mut begin_1);
            }
            FunctionalList_FunctionalList_NodeWithType::DropFront(&raw mut (*this).blocks_);
        }
        while (*this).blocks_.op_ne(other.blocks_) {
            let range_2: *const FunctionalList_NodeWithType = (*this).blocks_.Front();
            let mut begin_2: FunctionalList_NodeWithType_iterator = (*range_2).begin();
            let end_2: FunctionalList_NodeWithType_iterator = (*range_2).end();
            while begin_2.op_ne(end_2) {
                let state = *begin_2.op_deref();
                PersistentMap_pair_Node_ptr_usize_NodeWithType::Set(
                    &raw mut (*this).states_,
                    pair_Node_ptr_usize::new_Node_ptr_ref_usize_0(
                        state.node,
                        Self::depth(this, (*this).blocks_.Size()),
                    ),
                    NodeWithType::new(),
                );
                FunctionalList_NodeWithType_iterator::op_inc(&raw mut begin_2);
            }
            FunctionalList_FunctionalList_NodeWithType::DropFront(&raw mut (*this).blocks_);
            FunctionalList_FunctionalList_NodeWithType::DropFront(&raw mut other.blocks_);
        }
    }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    pub unsafe fn TakeStatesFromFirstControl(this: *mut Self, node: *mut Node) -> Reduction {
        // We just propagate the information from the control input (ideally,
        // we would only revisit control uses if there is change).
        let input = NodeProperties::GetControlInput(node, 0);
        if !NodeAuxData_bool_DefaultConstruct_bool::Get_Node_ptr(&raw const (*this).reduced_, input) {
            return Reducer::NoChange();
        }
        Self::UpdateStates(this, node, NodeAuxData_b7bc::Get_Node_ptr(&raw const (*this).node_states_, input))
    }
}

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    pub unsafe fn TakeStatesFromFirstControl(this: *mut Self, node: *mut Node) -> Reduction {
        // We just propagate the information from the control input (ideally,
        // we would only revisit control uses if there is change).
        let input = NodeProperties::GetControlInput(node, 0);
        if !NodeAuxData_bool_DefaultConstruct_bool::Get_Node_ptr(&raw const (*this).reduced_, input) {
            return Reducer::NoChange();
        }
        Self::UpdateStates(this, node, NodeAuxData_7969::Get_Node_ptr(&raw const (*this).node_states_, input))
    }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    pub unsafe fn UpdateStates(
        this: *mut Self,
        state_owner: *mut Node,
        new_state: ControlPathState_BranchCondition_0,
    ) -> Reduction {
        // Only signal that the node has {Changed} if its state has changed.
        let reduced_changed =
            NodeAuxData_bool_DefaultConstruct_bool::Set_Node_ptr(&raw mut (*this).reduced_, state_owner, &true);
        let node_states_changed =
            NodeAuxData_b7bc::Set_Node_ptr(&raw mut (*this).node_states_, state_owner, &raw const new_state);
        if reduced_changed || node_states_changed {
            return Reducer::Changed(state_owner);
        }
        Reducer::NoChange()
    }
}

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    pub unsafe fn UpdateStates(
        this: *mut Self,
        state_owner: *mut Node,
        new_state: ControlPathState_NodeWithType_1,
    ) -> Reduction {
        // Only signal that the node has {Changed} if its state has changed.
        let reduced_changed =
            NodeAuxData_bool_DefaultConstruct_bool::Set_Node_ptr(&raw mut (*this).reduced_, state_owner, &true);
        let node_states_changed =
            NodeAuxData_7969::Set_Node_ptr(&raw mut (*this).node_states_, state_owner, &raw const new_state);
        if reduced_changed || node_states_changed {
            return Reducer::Changed(state_owner);
        }
        Reducer::NoChange()
    }
}

impl AdvancedReducerWithControlPathState_BranchCondition_0 {
    pub unsafe fn UpdateStates_Node_ptr(
        this: *mut Self,
        state_owner: *mut Node,
        mut prev_states: ControlPathState_BranchCondition_0,
        additional_node: *mut Node,
        additional_state: BranchCondition,
        in_new_block: bool,
    ) -> Reduction {
        if in_new_block || ControlPathState_BranchCondition_0::IsEmpty(&raw mut prev_states) {
            ControlPathState_BranchCondition_0::AddStateInNewBlock(
                &raw mut prev_states,
                (*this).zone_,
                additional_node,
                additional_state,
            );
        } else {
            let original = NodeAuxData_b7bc::Get_Node_ptr(&raw const (*this).node_states_, state_owner);
            ControlPathState_BranchCondition_0::AddState(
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

impl AdvancedReducerWithControlPathState_NodeWithType_1 {
    pub unsafe fn UpdateStates_Node_ptr(
        this: *mut Self,
        state_owner: *mut Node,
        mut prev_states: ControlPathState_NodeWithType_1,
        additional_node: *mut Node,
        additional_state: NodeWithType,
        in_new_block: bool,
    ) -> Reduction {
        if in_new_block || ControlPathState_NodeWithType_1::IsEmpty(&raw mut prev_states) {
            ControlPathState_NodeWithType_1::AddStateInNewBlock(
                &raw mut prev_states,
                (*this).zone_,
                additional_node,
                additional_state,
            );
        } else {
            let original = NodeAuxData_7969::Get_Node_ptr(&raw const (*this).node_states_, state_owner);
            ControlPathState_NodeWithType_1::AddState(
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

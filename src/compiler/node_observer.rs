// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-observer.cc, src/compiler/node-observer.h

use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_bool_0};
use crate::lib::__tree::{__tree_iterator_f943, __tree_node_3baf};
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_u32_7b37};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneMap_u32_NodeObservation_ptr;

impl ObservableNodeState {
    pub unsafe fn ctor(this: *mut Self, node: *const Node, zone: *mut Zone) {
        (*this).id_ = Node::id(node);
        (*this).op_ = Node::op(node);
        (*this).type_ = NodeProperties::GetTypeOrAny(node);
    }
}

impl ObserveNodeManager {
    pub unsafe fn StartObserving(this: *mut Self, node: *mut Node, observer: *mut NodeObserver) {
        NodeObserver::set_has_observed_changes(observer);
        let observation: NodeObserver_Observation =
            ((**(observer as *const *const NodeObserver_vtable)).OnNodeCreated)(observer, node);
        if observation == node_observer_observation::kContinue {
            *map_u32_7b37::__Cr_op_index_u32_ref_b0cd2(&raw mut (*this).observations_.base, &mut Node::id(node)) =
                Zone::New_NodeObservation((*this).zone_, observer, node, (*this).zone_);
        }
    }

    pub unsafe fn OnNodeChanged(
        this: *mut Self,
        reducer_name: *const i8,
        old_node: *const Node,
        new_node: *const Node,
    ) {
        let it = map_u32_7b37::__Cr_find_u32_ref_f8be5(&raw mut (*this).observations_.base, &Node::id(old_node));
        if __Cr_op_eq_T_T_414b9::<u32, *mut NodeObservation, __tree_node_3baf>(
            it,
            map_u32_7b37::end(&raw mut (*this).observations_.base),
        ) {
            return;
        }
        rt::local!(new_state, ObservableNodeState);
        ObservableNodeState::ctor(new_state, new_node, (*this).zone_);
        let observation = (*__map_iterator::<__tree_iterator_f943>::__Cr_op_arrow_const_f7497(&raw const it)).second;
        if op_eq(&raw const (*observation).state, new_state) {
            return;
        }
        let old_state = (*observation).state;
        (*observation).state = *new_state;
        let result: NodeObserver_Observation = ((**((*observation).observer as *const *const NodeObserver_vtable))
            .OnNodeChanged)(
            (*observation).observer, reducer_name, new_node, &raw const old_state
        );
        if result == node_observer_observation::kStop {
            map_u32_7b37::__Cr_erase_u32_ref_d4a4b(&raw mut (*this).observations_.base, &Node::id(old_node));
        } else if old_node != new_node {
            map_u32_7b37::__Cr_erase_u32_ref_d4a4b(&raw mut (*this).observations_.base, &Node::id(old_node));
            *map_u32_7b37::__Cr_op_index_u32_ref_b0cd2(&raw mut (*this).observations_.base, &mut Node::id(new_node)) =
                observation;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObservableNodeState {
    pub id_: u32,
    pub op_: *const Operator,
    pub type_: Type,
}

impl ObservableNodeState {
    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }

    #[inline]
    pub unsafe fn op(this: *const Self) -> *const Operator { (*this).op_ }

    #[inline]
    pub unsafe fn opcode(this: *const Self) -> i16 { Operator::opcode((*this).op_) as i16 }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Type { (*this).type_ }
}

#[inline]
pub unsafe fn op_eq(lhs: *const ObservableNodeState, rhs: *const ObservableNodeState) -> bool {
    ObservableNodeState::id(lhs) == ObservableNodeState::id(rhs)
        && ObservableNodeState::op(lhs) == ObservableNodeState::op(rhs)
        && ObservableNodeState::type_(lhs).op_eq(ObservableNodeState::type_(rhs))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObserver_vtable {
    pub destroy: unsafe fn(*mut NodeObserver),
    pub delete: unsafe fn(*mut NodeObserver),
    pub OnNodeCreated: unsafe fn(*mut NodeObserver, *const Node) -> NodeObserver_Observation,
    pub OnNodeChanged:
        unsafe fn(*mut NodeObserver, *const i8, *const Node, *const ObservableNodeState) -> NodeObserver_Observation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObserver {
    pub vptr: *const rt::Table,
    pub has_observed_changes_: __Cr_atomic_d82f7<bool, __atomic_base_bool_0>,
}

pub static NodeObserver_VTABLE: rt::Const<(rt::VTable<NodeObserver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeObserver_vtable {
        destroy: NodeObserver::dtor,
        delete: |p0| unsafe {
            NodeObserver::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<NodeObserver>());
        },
        OnNodeCreated: NodeObserver::OnNodeCreated,
        OnNodeChanged: NodeObserver::OnNodeChanged,
    },
},));

pub type NodeObserver_Observation = i32;
pub mod node_observer_observation {
    pub const kContinue: i32 = 0;
    pub const kStop: i32 = 1;
}

impl NodeObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const NodeObserver_VTABLE.0.0.slots as *const rt::Table,
            has_observed_changes_: __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::__Cr_new_T_e4ee5(false),
        }
    }

    #[inline]
    pub unsafe fn OnNodeCreated(this: *mut Self, node: *const Node) -> NodeObserver_Observation {
        node_observer_observation::kContinue
    }

    #[inline]
    pub unsafe fn OnNodeChanged(
        this: *mut Self,
        reducer_name: *const i8,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        node_observer_observation::kContinue
    }

    #[inline]
    pub unsafe fn set_has_observed_changes(this: *mut Self) {
        __Cr_atomic_d82f7::<bool, __atomic_base_bool_0>::op_assign(&raw mut (*this).has_observed_changes_, true);
    }

    #[inline]
    pub unsafe fn has_observed_changes(this: *const Self) -> bool {
        __atomic_base_bool_0::to_bool(&raw const (*this).has_observed_changes_.base)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObservation {
    pub observer: *mut NodeObserver,
    pub state: ObservableNodeState,
}

impl NodeObservation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node_observer: *mut NodeObserver, node: *const Node, zone: *mut Zone) {
        (*this).observer = node_observer;
        ObservableNodeState::ctor(&raw mut (*this).state, node, zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeManager {
    pub zone_: *mut Zone,
    pub observations_: ZoneMap_u32_NodeObservation_ptr,
}

impl ObserveNodeManager {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        ZoneMap_u32_NodeObservation_ptr::ctor(&raw mut (*this).observations_, zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeInfo {
    pub observe_node_manager: *mut ObserveNodeManager,
    pub node_observer: *mut NodeObserver,
}

impl ObserveNodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            observe_node_manager: std::ptr::null_mut::<ObserveNodeManager>(),
            node_observer: std::ptr::null_mut::<NodeObserver>(),
        }
    }

    #[inline]
    pub unsafe fn new_ObserveNodeManager_ptr(manager: *mut ObserveNodeManager, observer: *mut NodeObserver) -> Self {
        Self { observe_node_manager: manager, node_observer: observer }
    }

    #[inline]
    pub unsafe fn StartObserving(self, node: *mut Node) {
        if !self.observe_node_manager.is_null() {
            ObserveNodeManager::StartObserving(self.observe_node_manager, node, self.node_observer);
        }
    }
}

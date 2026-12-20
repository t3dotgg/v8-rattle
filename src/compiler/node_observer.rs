// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-observer.cc, src/compiler/node-observer.h

use std::ptr;
use crate::lib::map;
use crate::lib::atomic::{AtomicBool, __atomic_base};
use crate::lib::map::{MapIteratorNodeObservation, MapNodeObservation};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::{ConstructWithZone, Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneMap;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObservableNodeState {
    pub id: u32,
    pub op: *const Operator,
    pub type_: Type,
}

impl ObservableNodeState {
    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn op(this: *const Self) -> *const Operator { (*this).op }

    #[inline]
    pub unsafe fn opcode(this: *const Self) -> i16 { Operator::opcode((*this).op) as i16 }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Type { (*this).type_ }
}

#[inline]
pub unsafe fn eq(lhs: *const ObservableNodeState, rhs: *const ObservableNodeState) -> bool {
    ObservableNodeState::id(lhs) == ObservableNodeState::id(rhs)
        && ObservableNodeState::op(lhs) == ObservableNodeState::op(rhs)
        && ObservableNodeState::type_(lhs).eq(ObservableNodeState::type_(rhs))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObserver {
    pub vptr: *const rt::Table,
    pub has_observed_changes: AtomicBool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeObserverObservation {
    Continue,
    Stop,
}

impl NodeObserverObservation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Continue as i32 || number > Self::Stop as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl NodeObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(NODE_OBSERVER_VTABLE), has_observed_changes: AtomicBool::from_value(false) }
    }

    #[inline(always)]
    pub unsafe fn dyn_on_node_created(this: *mut Self, node: *const Node) -> NodeObserverObservation {
        NodeObserverObservation::from_raw(((**(this as *const *const NodeObserverVtable)).on_node_created)(this, node))
    }

    #[inline]
    pub unsafe fn on_node_created(this: *mut Self, node: *const Node) -> NodeObserverObservation {
        NodeObserverObservation::Continue
    }

    #[inline(always)]
    pub unsafe fn dyn_on_node_changed(
        this: *mut Self,
        reducer_name: *const i8,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        NodeObserverObservation::from_raw(((**(this as *const *const NodeObserverVtable)).on_node_changed)(
            this,
            reducer_name,
            node,
            old_state,
        ))
    }

    #[inline]
    pub unsafe fn on_node_changed(
        this: *mut Self,
        reducer_name: *const i8,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        NodeObserverObservation::Continue
    }

    #[inline]
    pub unsafe fn set_has_observed_changes(this: *mut Self) {
        AtomicBool::assign(&raw mut (*this).has_observed_changes, true);
    }

    #[inline]
    pub unsafe fn has_observed_changes(this: *const Self) -> bool {
        __atomic_base::to_value(&raw const (*this).has_observed_changes.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObserverVtable {
    pub destroy: unsafe fn(*mut NodeObserver),
    pub delete: unsafe fn(*mut NodeObserver),
    pub on_node_created: unsafe fn(*mut NodeObserver, *const Node) -> i32,
    pub on_node_changed: unsafe fn(*mut NodeObserver, *const i8, *const Node, *const ObservableNodeState) -> i32,
}

pub static NODE_OBSERVER_VTABLE: rt::Const<(rt::VTable<NodeObserverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NodeObserverVtable {
        destroy: NodeObserver::destroy,
        delete: |p0| unsafe {
            NodeObserver::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<NodeObserver>());
        },
        on_node_created: |p0, p1| unsafe { NodeObserver::on_node_created(p0, p1) as i32 },
        on_node_changed: |p0, p1, p2, p3| unsafe { NodeObserver::on_node_changed(p0, p1, p2, p3) as i32 },
    },
},));

impl NodeObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObservation {
    pub observer: *mut NodeObserver,
    pub state: ObservableNodeState,
}

impl NodeObservation {
    #[inline]
    pub unsafe fn construct(this: *mut Self, node_observer: *mut NodeObserver, node: *const Node, zone: *mut Zone) {
        (*this).observer = node_observer;
        ObservableNodeState::construct(&raw mut (*this).state, node, zone);
        rt::dcheck!(!node_observer.is_null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeManager {
    pub zone: *mut Zone,
    pub observations: ZoneMap<u32, *mut NodeObservation>,
}

impl ObserveNodeManager {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        ZoneMap::construct(&raw mut (*this).observations, zone);
    }
}

rt::forward!(ObserveNodeManager as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeInfo {
    pub observe_node_manager: *mut ObserveNodeManager,
    pub node_observer: *mut NodeObserver,
}

impl ObserveNodeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { observe_node_manager: ptr::null_mut(), node_observer: ptr::null_mut() } }

    #[inline]
    pub unsafe fn with_manager(manager: *mut ObserveNodeManager, observer: *mut NodeObserver) -> Self {
        Self { observe_node_manager: manager, node_observer: observer }
    }

    #[inline]
    pub unsafe fn start_observing(self, node: *mut Node) {
        if !self.observe_node_manager.is_null() {
            rt::dcheck!(!self.node_observer.is_null());
            ObserveNodeManager::start_observing(self.observe_node_manager, node, self.node_observer);
        }
    }
}

impl ObservableNodeState {
    pub unsafe fn construct(this: *mut Self, node: *const Node, zone: *mut Zone) {
        (*this).id = Node::id(node);
        (*this).op = Node::op(node);
        (*this).type_ = NodeProperties::get_type_or_any(node);
    }
}

impl ObserveNodeManager {
    pub unsafe fn start_observing(this: *mut Self, node: *mut Node, observer: *mut NodeObserver) {
        rt::dcheck!(!node.is_null());
        rt::dcheck!(!observer.is_null());
        // DCHECK(observations.find(node->id()) == observations.end());
        NodeObserver::set_has_observed_changes(observer);
        let observation = NodeObserver::dyn_on_node_created(observer, node);
        if matches!(observation, NodeObserverObservation::Continue) {
            *MapNodeObservation::index(&raw mut (*this).observations.base, &mut Node::id(node)) =
                Zone::make_node_observation((*this).zone, observer, node, (*this).zone);
            // DCHECK_EQ(observation, NodeObserver::Observation::Stop);
        }
    }

    pub unsafe fn on_node_changed(
        this: *mut Self,
        reducer_name: *const i8,
        old_node: *const Node,
        new_node: *const Node,
    ) {
        let it = MapNodeObservation::find_mut(&raw mut (*this).observations.base, &Node::id(old_node));
        if map::eq(it, MapNodeObservation::end_mut(&raw mut (*this).observations.base)) {
            return;
        }
        rt::local!(new_state = ObservableNodeState::construct(new_node, (*this).zone));
        let observation = (*MapIteratorNodeObservation::arrow(&raw const it)).second;
        if eq(&raw const (*observation).state, new_state) {
            return;
        }
        let old_state = (*observation).state;
        (*observation).state = *new_state;
        let result =
            NodeObserver::dyn_on_node_changed((*observation).observer, reducer_name, new_node, &raw const old_state);
        if matches!(result, NodeObserverObservation::Stop) {
            MapNodeObservation::erase_value::<(), ()>(&raw mut (*this).observations.base, &Node::id(old_node));
        } else if old_node != new_node {
            MapNodeObservation::erase_value::<(), ()>(&raw mut (*this).observations.base, &Node::id(old_node));
            *MapNodeObservation::index(&raw mut (*this).observations.base, &mut Node::id(new_node)) = observation;
        }
    }
}

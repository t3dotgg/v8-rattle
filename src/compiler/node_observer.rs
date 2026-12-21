// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-observer.cc, src/compiler/node-observer.h

use std::ptr;
use crate::lib::map;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, __cxx_atomic_base_impl};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneMap;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObservableNodeState {
    pub id: u32,
    pub op: Ptr<Operator>,
    pub type_: Type,
}

impl ObservableNodeState {
    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn op(&self) -> Ptr<Operator> { self.op }

    #[inline]
    pub unsafe fn opcode(&self) -> i16 { self.op.opcode() as i16 }

    #[inline]
    pub unsafe fn type_(&self) -> Type { self.type_ }
}

#[inline]
pub unsafe fn eq(lhs: Ptr<ObservableNodeState>, rhs: Ptr<ObservableNodeState>) -> bool {
    lhs.id() == rhs.id() && lhs.op() == rhs.op() && lhs.type_().eq(rhs.type_())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObserver {
    pub vptr: Ptr<rt::Table>,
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
        Self { vptr: Ptr::new(rt::table!(NODE_OBSERVER_VTABLE)), has_observed_changes: AtomicBool::from_value(false) }
    }

    #[inline(always)]
    pub unsafe fn dyn_on_node_created(&self, node: Ptr<Node>) -> NodeObserverObservation {
        NodeObserverObservation::from_raw(((*self.p().cast::<Ptr<NodeObserverVtable>>()).on_node_created)(
            self.p().raw(),
            node.raw(),
        ))
    }

    #[inline]
    pub unsafe fn on_node_created(&self, node: Ptr<Node>) -> NodeObserverObservation {
        NodeObserverObservation::Continue
    }

    #[inline(always)]
    pub unsafe fn dyn_on_node_changed(
        &self,
        reducer_name: Ptr<i8>,
        node: Ptr<Node>,
        old_state: Ptr<ObservableNodeState>,
    ) -> NodeObserverObservation {
        NodeObserverObservation::from_raw(((*self.p().cast::<Ptr<NodeObserverVtable>>()).on_node_changed)(
            self.p().raw(),
            reducer_name.raw(),
            node.raw(),
            old_state.raw(),
        ))
    }

    #[inline]
    pub unsafe fn on_node_changed(
        &self,
        reducer_name: Ptr<i8>,
        node: Ptr<Node>,
        old_state: Ptr<ObservableNodeState>,
    ) -> NodeObserverObservation {
        NodeObserverObservation::Continue
    }

    #[inline]
    pub unsafe fn set_has_observed_changes(&self) { self.has_observed_changes.assign(true); }

    #[inline]
    pub unsafe fn has_observed_changes(&self) -> bool {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::to_value(&self.has_observed_changes)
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<NodeObserver>());
        },
        on_node_created: |p0, p1| unsafe { (*p0).on_node_created(Ptr::new(p1)) as i32 },
        on_node_changed: |p0, p1, p2, p3| unsafe {
            (*p0).on_node_changed(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) as i32
        },
    },
},));

rt::derives!(NodeObserver as ZoneObject);

impl NodeObserver {
    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeObservation {
    pub observer: Ptr<NodeObserver>,
    pub state: ObservableNodeState,
}

impl NodeObservation {
    #[inline]
    pub unsafe fn construct(&self, node_observer: Ptr<NodeObserver>, node: Ptr<Node>, zone: Ptr<Zone>) {
        self.m().observer = node_observer;
        self.state.construct(node, zone);
        rt::dcheck!(!node_observer.is_null());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeManager {
    pub zone: Ptr<Zone>,
    pub observations: ZoneMap<u32, Ptr<NodeObservation>>,
}

impl ObserveNodeManager {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.observations.construct(zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeInfo {
    pub observe_node_manager: Ptr<ObserveNodeManager>,
    pub node_observer: Ptr<NodeObserver>,
}

impl ObserveNodeInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { observe_node_manager: Ptr::null(), node_observer: Ptr::null() } }

    #[inline]
    pub unsafe fn with_manager(manager: Ptr<ObserveNodeManager>, observer: Ptr<NodeObserver>) -> Self {
        Self { observe_node_manager: manager, node_observer: observer }
    }

    #[inline]
    pub unsafe fn start_observing(self, node: Ptr<Node>) {
        if !self.observe_node_manager.is_null() {
            rt::dcheck!(!self.node_observer.is_null());
            self.observe_node_manager.start_observing(node, self.node_observer);
        }
    }
}

impl ObservableNodeState {
    pub unsafe fn construct(&self, node: Ptr<Node>, zone: Ptr<Zone>) {
        self.m().id = node.id();
        self.m().op = node.op();
        self.m().type_ = NodeProperties::get_type_or_any(node);
    }
}

impl ObserveNodeManager {
    pub unsafe fn start_observing(&self, node: Ptr<Node>, observer: Ptr<NodeObserver>) {
        rt::dcheck!(!node.is_null());
        rt::dcheck!(!observer.is_null());
        // DCHECK(observations.find(node->id()) == observations.end());
        observer.set_has_observed_changes();
        let observation = observer.dyn_on_node_created(node);
        if matches!(observation, NodeObserverObservation::Continue) {
            *self.observations.index(Ptr::to(&mut node.id())).m() =
                self.zone.make_node_observation(observer, node, self.zone);
            // DCHECK_EQ(observation, NodeObserver::Observation::Stop);
        }
    }

    pub unsafe fn on_node_changed(&self, reducer_name: Ptr<i8>, old_node: Ptr<Node>, new_node: Ptr<Node>) {
        let it = self.observations.find_mut(Ptr::to(&mut old_node.id()));
        if map::eq(it, self.observations.end_mut()) {
            return;
        }
        rt::local!(new_state = ObservableNodeState::construct(new_node, self.zone));
        let observation = it.arrow().second;
        if eq(observation.state.p(), new_state) {
            return;
        }
        let old_state = observation.state;
        observation.m().state = *new_state;
        let result = observation.observer.dyn_on_node_changed(reducer_name, new_node, old_state.p());
        if matches!(result, NodeObserverObservation::Stop) {
            self.observations.erase_value(Ptr::to(&mut old_node.id()));
        } else if old_node != new_node {
            self.observations.erase_value(Ptr::to(&mut old_node.id()));
            *self.observations.index(Ptr::to(&mut new_node.id())).m() = observation;
        }
    }
}

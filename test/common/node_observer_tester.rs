// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/node-observer-tester.h

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_4};
use crate::src::base::logging::check;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver, NodeObserverObservation, ObservableNodeState};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::ZoneObject;
use rt::{Place as _, Ptr, Text as _};

/// Helpers to test TurboFan compilation using the %ObserveNode intrinsic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeScope {
    pub isolate: Ptr<Isolate>,
}

impl ObserveNodeScope {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, node_observer: Ptr<NodeObserver>) -> Self {
        let this = Self { isolate };
        rt::dcheck!(!this.isolate.is_null());
        rt::dcheck!(this.isolate.node_observer().is_null());
        this.isolate.set_node_observer(node_observer);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(!self.isolate.node_observer().is_null());
        // Checks that the code wrapped by %ObserveNode() was actually compiled in
        // the test.
        check!(
            self.isolate.node_observer().has_observed_changes(),
            c"isolate_->node_observer()->has_observed_changes()"
        );
        self.isolate.set_node_observer(Ptr::null());
    }
}

impl rt::Destroy for ObserveNodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObserveNodeScope) { ObserveNodeScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreationObserver {
    pub base: NodeObserver,
    pub handler: function<*const __policy_storage, *const Node>,
}

rt::derives!(CreationObserver, base: NodeObserver);

impl CreationObserver {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CREATION_OBSERVER_VTABLE));
        self.handler.destroy();
        NodeObserver::destroy(self);
    }

    #[inline]
    pub unsafe fn new(handler: Ptr<function<*const __policy_storage, *const Node>>) -> Self {
        let mut this = Self { base: NodeObserver::new(), handler: function::new_copy(handler) };
        this.vptr = Ptr::new(rt::table!(CREATION_OBSERVER_VTABLE));
        // DCHECK(handler);
        this
    }

    #[inline]
    pub unsafe fn on_node_created(&self, node: Ptr<Node>) -> NodeObserverObservation {
        self.handler.call(node);
        NodeObserverObservation::Stop
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreationObserverVtable {
    pub destroy: unsafe fn(*mut CreationObserver),
    pub delete: unsafe fn(*mut CreationObserver),
    pub on_node_created: unsafe fn(*mut CreationObserver, *const Node) -> i32,
    pub on_node_changed: unsafe fn(*mut CreationObserver, *const i8, *const Node, *const ObservableNodeState) -> i32,
}

pub static CREATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<CreationObserverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreationObserverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreationObserver>());
        },
        on_node_created: |p0, p1| unsafe { (*p0).on_node_created(Ptr::new(p1)) as i32 },
        on_node_changed: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut NodeObserver).on_node_changed(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) as i32
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModificationObserver {
    pub base: NodeObserver,
    pub on_created_handler: function<*const __policy_storage, *const Node>,
    pub on_changed_handler: function_4<*const Node, *const ObservableNodeState, i32>,
}

rt::derives!(ModificationObserver, base: NodeObserver);

impl ModificationObserver {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MODIFICATION_OBSERVER_VTABLE));
        self.on_changed_handler.destroy();
        self.on_created_handler.destroy();
        NodeObserver::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        on_created_handler: Ptr<function<*const __policy_storage, *const Node>>,
        on_changed_handler: Ptr<function_4<*const Node, *const ObservableNodeState, i32>>,
    ) {
        *self.p().cast::<NodeObserver>().m() = NodeObserver::new();
        self.m().vptr = Ptr::new(rt::table!(MODIFICATION_OBSERVER_VTABLE));
        self.m().on_created_handler = function::new_copy(on_created_handler);
        self.m().on_changed_handler = function_4::new_copy(on_changed_handler);
        // DCHECK(on_created_handler);
        // DCHECK(on_changed_handler);
    }

    #[inline]
    pub unsafe fn on_node_created(&self, node: Ptr<Node>) -> NodeObserverObservation {
        self.on_created_handler.call(node);
        NodeObserverObservation::Continue
    }

    #[inline]
    pub unsafe fn on_node_changed(
        &self,
        reducer_name: Ptr<i8>,
        node: Ptr<Node>,
        old_state: Ptr<ObservableNodeState>,
    ) -> NodeObserverObservation {
        self.on_changed_handler.call(node, old_state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModificationObserverVtable {
    pub destroy: unsafe fn(*mut ModificationObserver),
    pub delete: unsafe fn(*mut ModificationObserver),
    pub on_node_created: unsafe fn(*mut ModificationObserver, *const Node) -> i32,
    pub on_node_changed:
        unsafe fn(*mut ModificationObserver, *const i8, *const Node, *const ObservableNodeState) -> i32,
}

impl rt::Destroy for ModificationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModificationObserver) { ModificationObserver::destroy(&*this) }
}

pub static MODIFICATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<ModificationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ModificationObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ModificationObserver>());
            },
            on_node_created: |p0, p1| unsafe { (*p0).on_node_created(Ptr::new(p1)) as i32 },
            on_node_changed: |p0, p1, p2, p3| unsafe {
                (*p0).on_node_changed(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) as i32
            },
        },
    },));

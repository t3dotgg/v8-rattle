// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/node-observer-tester.h

use crate::lib::functional::{__policy_storage, function, function_4};
use crate::src::base::logging::check;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver, NodeObserverObservation, ObservableNodeState};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::ZoneObject;

/// Helpers to test TurboFan compilation using the %ObserveNode intrinsic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeScope {
    pub isolate: *mut Isolate,
}

impl ObserveNodeScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, node_observer: *mut NodeObserver) -> Self {
        let this = Self { isolate };
        Isolate::set_node_observer(this.isolate, node_observer);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Checks that the code wrapped by %ObserveNode() was actually compiled in
        // the test.
        check!(
            NodeObserver::has_observed_changes(Isolate::node_observer((*this).isolate)),
            c"isolate_->node_observer()->has_observed_changes()"
        );
        Isolate::set_node_observer((*this).isolate, std::ptr::null_mut::<NodeObserver>());
    }
}

impl rt::Destroy for ObserveNodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObserveNodeScope) { ObserveNodeScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreationObserver {
    pub base: NodeObserver,
    pub handler: function<*const __policy_storage, *const Node>,
}

impl CreationObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CREATION_OBSERVER_VTABLE);
        function::<*const __policy_storage, *const Node>::destroy(&raw mut (*this).handler);
        NodeObserver::destroy(this as *mut NodeObserver);
    }

    #[inline]
    pub unsafe fn new(handler: *mut function<*const __policy_storage, *const Node>) -> Self {
        let mut this = Self {
            base: NodeObserver::new(),
            handler: function::<*const __policy_storage, *const Node>::new_copy(handler),
        };
        this.base.vptr = rt::table!(CREATION_OBSERVER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn on_node_created(this: *mut Self, node: *const Node) -> NodeObserverObservation {
        function::<*const __policy_storage, *const Node>::call_2(&raw const (*this).handler, node);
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
    type_info: std::ptr::null(),
    slots: CreationObserverVtable {
        destroy: CreationObserver::destroy,
        delete: |p0| unsafe {
            CreationObserver::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreationObserver>());
        },
        on_node_created: |p0, p1| unsafe { CreationObserver::on_node_created(p0, p1) as i32 },
        on_node_changed: |p0, p1, p2, p3| unsafe {
            NodeObserver::on_node_changed(p0 as *mut NodeObserver, p1, p2, p3) as i32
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

impl ModificationObserver {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MODIFICATION_OBSERVER_VTABLE);
        function_4::<*const Node, *const ObservableNodeState, i32>::destroy(&raw mut (*this).on_changed_handler);
        function::<*const __policy_storage, *const Node>::destroy(&raw mut (*this).on_created_handler);
        NodeObserver::destroy(this as *mut NodeObserver);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        on_created_handler: *mut function<*const __policy_storage, *const Node>,
        on_changed_handler: *mut function_4<*const Node, *const ObservableNodeState, i32>,
    ) {
        *(this as *mut NodeObserver) = NodeObserver::new();
        (*this).base.vptr = rt::table!(MODIFICATION_OBSERVER_VTABLE);
        (*this).on_created_handler = function::<*const __policy_storage, *const Node>::new_copy(on_created_handler);
        (*this).on_changed_handler =
            function_4::<*const Node, *const ObservableNodeState, i32>::new_copy(on_changed_handler);
    }

    #[inline]
    pub unsafe fn on_node_created(this: *mut Self, node: *const Node) -> NodeObserverObservation {
        function::<*const __policy_storage, *const Node>::call_2(&raw const (*this).on_created_handler, node);
        NodeObserverObservation::Continue
    }

    #[inline]
    pub unsafe fn on_node_changed(
        this: *mut Self,
        reducer_name: *const i8,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        function_4::<*const Node, *const ObservableNodeState, i32>::call(
            &raw const (*this).on_changed_handler,
            node,
            old_state,
        )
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
    unsafe fn destroy(this: *mut ModificationObserver) { ModificationObserver::destroy(this) }
}

pub static MODIFICATION_OBSERVER_VTABLE: rt::Const<(rt::VTable<ModificationObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModificationObserverVtable {
            destroy: ModificationObserver::destroy,
            delete: |p0| unsafe {
                ModificationObserver::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ModificationObserver>());
            },
            on_node_created: |p0, p1| unsafe { ModificationObserver::on_node_created(p0, p1) as i32 },
            on_node_changed: |p0, p1, p2, p3| unsafe { ModificationObserver::on_node_changed(p0, p1, p2, p3) as i32 },
        },
    },));

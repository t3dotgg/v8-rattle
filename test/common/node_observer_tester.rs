// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/node-observer-tester.h

use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_83bf0, __policy_storage};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{
    NodeObserver, NodeObserver_Observation, ObservableNodeState, node_observer_observation,
};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::ZoneObject;

/// Helpers to test TurboFan compilation using the %ObserveNode intrinsic.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObserveNodeScope {
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for ObserveNodeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObserveNodeScope) { ObserveNodeScope::dtor(this) }
}

impl ObserveNodeScope {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, node_observer: *mut NodeObserver) -> Self {
        let this = Self { isolate_: isolate };
        Isolate::set_node_observer(this.isolate_, node_observer);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Checks that the code wrapped by %ObserveNode() was actually compiled in
        // the test.
        rt::check!(
            NodeObserver::has_observed_changes(Isolate::node_observer((*this).isolate_)),
            V8_Fatal,
            c"isolate_->node_observer()->has_observed_changes()"
        );
        Isolate::set_node_observer((*this).isolate_, std::ptr::null_mut::<NodeObserver>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreationObserver {
    pub base: NodeObserver,
    pub handler_: __Cr_function_703b7<*const __policy_storage, *const Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreationObserver_vtable {
    pub destroy: unsafe fn(*mut CreationObserver),
    pub delete: unsafe fn(*mut CreationObserver),
    pub OnNodeCreated: unsafe fn(*mut CreationObserver, *const Node) -> NodeObserver_Observation,
    pub OnNodeChanged: unsafe fn(
        *mut CreationObserver,
        *const i8,
        *const Node,
        *const ObservableNodeState,
    ) -> NodeObserver_Observation,
}

pub static CreationObserver_VTABLE: rt::Const<(rt::VTable<CreationObserver_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CreationObserver_vtable {
        destroy: CreationObserver::dtor,
        delete: |p0| unsafe {
            CreationObserver::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CreationObserver>());
        },
        OnNodeCreated: CreationObserver::OnNodeCreated,
        OnNodeChanged: |p0, p1, p2, p3| unsafe { NodeObserver::OnNodeChanged(p0 as *mut NodeObserver, p1, p2, p3) },
    },
},));

impl CreationObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CreationObserver_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_dtor_fdcd5(&raw mut (*this).handler_);
        NodeObserver::dtor(this as *mut NodeObserver);
    }

    #[inline]
    pub unsafe fn new(handler: *mut __Cr_function_703b7<*const __policy_storage, *const Node>) -> Self {
        let mut this = Self {
            base: NodeObserver::new(),
            handler_: __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_new_function_fn_ref_e8118(
                handler,
            ),
        };
        this.base.vptr = &raw const CreationObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn OnNodeCreated(this: *mut Self, node: *const Node) -> NodeObserver_Observation {
        __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_call_T_const_fdabb(
            &raw const (*this).handler_,
            node,
        );
        node_observer_observation::kStop
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModificationObserver {
    pub base: NodeObserver,
    pub on_created_handler_: __Cr_function_703b7<*const __policy_storage, *const Node>,
    pub on_changed_handler_: __Cr_function_fn_83bf0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModificationObserver_vtable {
    pub destroy: unsafe fn(*mut ModificationObserver),
    pub delete: unsafe fn(*mut ModificationObserver),
    pub OnNodeCreated: unsafe fn(*mut ModificationObserver, *const Node) -> NodeObserver_Observation,
    pub OnNodeChanged: unsafe fn(
        *mut ModificationObserver,
        *const i8,
        *const Node,
        *const ObservableNodeState,
    ) -> NodeObserver_Observation,
}

impl rt::Destroy for ModificationObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModificationObserver) { ModificationObserver::dtor(this) }
}

pub static ModificationObserver_VTABLE: rt::Const<(rt::VTable<ModificationObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ModificationObserver_vtable {
            destroy: ModificationObserver::dtor,
            delete: |p0| unsafe {
                ModificationObserver::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<ModificationObserver>());
            },
            OnNodeCreated: ModificationObserver::OnNodeCreated,
            OnNodeChanged: ModificationObserver::OnNodeChanged,
        },
    },));

impl ModificationObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ModificationObserver_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_83bf0::__Cr_dtor_7c992(&raw mut (*this).on_changed_handler_);
        __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_dtor_fdcd5(
            &raw mut (*this).on_created_handler_,
        );
        NodeObserver::dtor(this as *mut NodeObserver);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        on_created_handler: *mut __Cr_function_703b7<*const __policy_storage, *const Node>,
        on_changed_handler: *mut __Cr_function_fn_83bf0,
    ) {
        *(this as *mut NodeObserver) = NodeObserver::new();
        (*this).base.vptr = &raw const ModificationObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).on_created_handler_ =
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_new_function_fn_ref_e8118(
                on_created_handler,
            );
        (*this).on_changed_handler_ = __Cr_function_fn_83bf0::__Cr_new_function_fn_ref_5d366(on_changed_handler);
    }

    #[inline]
    pub unsafe fn OnNodeCreated(this: *mut Self, node: *const Node) -> NodeObserver_Observation {
        __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_call_T_const_fdabb(
            &raw const (*this).on_created_handler_,
            node,
        );
        node_observer_observation::kContinue
    }

    #[inline]
    pub unsafe fn OnNodeChanged(
        this: *mut Self,
        reducer_name: *const i8,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        __Cr_function_fn_83bf0::__Cr_call_T_T_const_041fd(&raw const (*this).on_changed_handler_, node, old_state)
    }
}

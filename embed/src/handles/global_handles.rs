// Copyright 2009 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h, src/handles/global-handles.cc, src/handles/global-handles.h
// What libv8.so has in another form than src/handles/global_handles.rs, or alone.

use super::*;
use crate::include::v8_persistent_handle::PersistentHandleVisitorVtable;
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingPhantomCallback {
    pub callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
    pub parameter: *mut rt::c_void,
    pub embedder_fields: [*mut rt::c_void; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
}

impl PendingPhantomCallback {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        parameter: *mut rt::c_void,
        embedder_fields: *mut *mut rt::c_void,
    ) -> Self {
        let mut this = Self { callback, parameter, embedder_fields: rt::room!([*mut rt::c_void; 2]) };
        for i in 0..EMBEDDER_FIELDS_IN_WEAK_CALLBACK {
            *(&raw mut this.embedder_fields as *mut *mut rt::c_void).offset(i as isize) =
                *embedder_fields.offset(i as isize);
        }
        this
    }

    #[inline]
    pub unsafe fn callback(this: *const Self) -> Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)> {
        (*this).callback
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalHandlesNode {
    pub base: NodeBase,
    /// Handle specific callback - might be a weak reference in disguise.
    pub weak_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
}

impl GlobalHandlesNode {
    #[inline]
    pub unsafe fn make_weak_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        phantom_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        type_: WeakCallbackType,
    ) {
        let _cmp = cmp_ne_impl_usize((*this).base.object, GLOBAL_HANDLE_ZAP_VALUE);
        rt::check!(_cmp, v8_fatal, c"object_ != kGlobalHandleZapValue");
        Self::set_state(this, GlobalHandlesNodeState::WEAK);
        match type_ {
            WeakCallbackType::Parameter => {
                Self::set_weakness_type(this, WeaknessType::Callback);
            }
            WeakCallbackType::InternalFields => {
                Self::set_weakness_type(this, WeaknessType::CallbackWithTwoEmbedderFields);
            }
        }
        NodeBase::set_parameter(this as *mut NodeBase, parameter);
        (*this).weak_callback = phantom_callback;
    }
}

impl GlobalHandles {
    /// Make the global handle weak and set the callback parameter for the
    /// handle.  When the garbage collector recognizes that only weak global
    /// handles point to an object the callback function is invoked (for each
    /// handle) with the handle and corresponding parameter as arguments.  By
    /// default the handle still contains a pointer to the object that is being
    /// collected.  For this reason the object is not collected until the next
    /// GC.  For a phantom weak handle the handle is cleared (set to a Smi)
    /// before the callback is invoked, but the handle can still be identified
    /// in the callback by using the location() of the handle.
    pub unsafe fn make_weak_usize(
        location: *mut usize,
        parameter: *mut rt::c_void,
        phantom_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        type_: WeakCallbackType,
    ) {
        GlobalHandlesNode::make_weak_void(NodeBase::from_location(location), parameter, phantom_callback, type_);
    }
}

impl PendingPhantomCallback {
    pub unsafe fn invoke(this: *mut Self, isolate: *mut Isolate, type_: InvocationType) {
        let mut callback_addr: *mut Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)> =
            std::ptr::null_mut::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>();
        if matches!(type_, InvocationType::FirstPass) {
            callback_addr = &raw mut (*this).callback;
        }
        let data = WeakCallbackInfoVoid::new(
            isolate as *mut v8_isolate::Isolate,
            (*this).parameter,
            &raw mut (*this).embedder_fields as *mut *mut rt::c_void,
            callback_addr,
        );
        let callback = (*this).callback;
        (*this).callback = None;
        rt::known(callback)(&raw const data);
    }
}

impl GlobalHandles {
    pub unsafe fn apply_persistent_handle_visitor(
        this: *mut Self,
        visitor: *mut PersistentHandleVisitor,
        node: *mut GlobalHandlesNode,
    ) {
        let mut value = NodeBase::handle(node as *mut NodeBase).base.location();
        ((**(visitor as *const *const PersistentHandleVisitorVtable)).visit_persistent_handle)(
            visitor,
            &raw mut value as *mut Persistent<Value>,
            NodeBase::wrapper_class_id(node as *const NodeBase),
        );
    }
}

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
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingPhantomCallback {
    pub callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
    pub parameter: Ptr<rt::c_void>,
    pub embedder_fields: [Ptr<rt::c_void>; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
}

impl PendingPhantomCallback {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        parameter: Ptr<rt::c_void>,
        embedder_fields: Ptr<Ptr<rt::c_void>>,
    ) -> Self {
        let mut this = Self { callback, parameter, embedder_fields: rt::room!([Ptr<rt::c_void>; 2]) };
        for i in 0..EMBEDDER_FIELDS_IN_WEAK_CALLBACK {
            *this.embedder_fields.p().cast::<Ptr<rt::c_void>>().offset(i as isize).m() =
                *embedder_fields.offset(i as isize);
        }
        this
    }

    #[inline]
    pub unsafe fn callback(&self) -> Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)> { self.callback }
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
        &self,
        parameter: Ptr<rt::c_void>,
        phantom_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        type_: WeakCallbackType,
    ) {
        let _cmp = self.object != GLOBAL_HANDLE_ZAP_VALUE;
        rt::check!(_cmp, v8_fatal, c"object_ != kGlobalHandleZapValue");
        self.set_state(GlobalHandlesNodeState::WEAK);
        match type_ {
            WeakCallbackType::Parameter => {
                self.set_weakness_type(WeaknessType::Callback);
            }
            WeakCallbackType::InternalFields => {
                self.set_weakness_type(WeaknessType::CallbackWithTwoEmbedderFields);
            }
        }
        self.set_parameter(parameter);
        self.m().weak_callback = phantom_callback;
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
        location: Ptr<usize>,
        parameter: Ptr<rt::c_void>,
        phantom_callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        type_: WeakCallbackType,
    ) {
        NodeBase::from_location(location).make_weak_void(parameter, phantom_callback, type_);
    }
}

impl PendingPhantomCallback {
    pub unsafe fn invoke(&self, isolate: Ptr<Isolate>, type_: InvocationType) {
        let mut callback_addr: Ptr<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>> = Ptr::null();
        if matches!(type_, InvocationType::FirstPass) {
            callback_addr = self.callback.p();
        }
        let data =
            WeakCallbackInfoVoid::new(isolate.cast(), self.parameter, self.embedder_fields.p().cast(), callback_addr);
        let callback = self.callback;
        self.m().callback = None;
        rt::known(callback)(data.p().raw());
    }
}

impl GlobalHandles {
    pub unsafe fn apply_persistent_handle_visitor(
        &self,
        visitor: Ptr<PersistentHandleVisitor>,
        node: Ptr<GlobalHandlesNode>,
    ) {
        let mut value = node.handle().location();
        ((*visitor.cast::<Ptr<PersistentHandleVisitorVtable>>()).visit_persistent_handle)(
            visitor.raw(),
            value.p().raw() as *mut Persistent<Value>,
            node.wrapper_class_id(),
        );
    }
}

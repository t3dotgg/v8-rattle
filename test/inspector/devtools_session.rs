// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/devtools-session.cc, test/inspector/devtools-session.h

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_inspector::{
    StringView, V8EmbedderState, V8Inspector, V8InspectorSession, V8Inspector_Channel, V8Inspector_Channel_vtable,
    V8Inspector_ClientTrustLevel, V8Inspector_ManagedChannel, V8Inspector_SessionPauseState,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::SealHandleScope;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_StringBuffer;
use crate::src::base::logging::V8_Fatal;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::test_::common::copies::include::cppgc::allocation::MakeGarbageCollected_DevToolsSession_41b3;

impl DevToolsSession {
    pub unsafe fn Connect(
        isolate: *mut Isolate,
        inspector: *mut V8Inspector,
        mut context_group_id: i32,
        state: *const StringView,
        client_trust_level: V8Inspector_ClientTrustLevel,
        pause_state: V8Inspector_SessionPauseState,
        mut channel: shared_ptr<V8Inspector_Channel, *mut V8Inspector_Channel>,
        embedder_state: *mut V8EmbedderState,
    ) -> *mut Self {
        let _channel = rt::guard(&raw mut channel);
        rt::local!(seal_handle_scope, SealHandleScope);
        SealHandleScope::ctor(seal_handle_scope, isolate);
        let _seal_handle_scope = rt::guard(seal_handle_scope);
        let session = MakeGarbageCollected_DevToolsSession_41b3(
            CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)),
            {
                *DevToolsSession_last_session_id_.p() = (*DevToolsSession_last_session_id_.p()).wrapping_add(1);
                DevToolsSession_last_session_id_.p()
            },
            &raw mut context_group_id,
            &raw mut channel,
        );
        shared_ptr::<V8InspectorSession, *mut V8InspectorSession>::__Cr_op_assign_T_9eac1(
            &raw mut (*session).v8_session_,
            &mut rt::scoped(V8InspectorImpl::connectShared_ManagedChannel_ptr(
                inspector as *mut V8InspectorImpl,
                context_group_id,
                session as *mut V8Inspector_ManagedChannel,
                *state,
                client_trust_level,
                pause_state,
                &mut rt::scoped(V8EmbedderState::new_V8EmbedderState_ref(embedder_state)).0,
            ))
            .0,
        );
        session
    }

    pub unsafe fn Disconnect(this: *mut Self) {
        rt::check!((*this).v8_session_.__Cr_to_bool_const_8afed(), V8_Fatal, c"v8_session_");
        shared_ptr::<V8InspectorSession, *mut V8InspectorSession>::reset(&raw mut (*this).v8_session_);
        (*this).disconnected_ = true;
    }

    pub unsafe fn ctor(
        this: *mut Self,
        session_id: i32,
        context_group_id: i32,
        mut channel: shared_ptr<V8Inspector_Channel, *mut V8Inspector_Channel>,
    ) {
        let _channel = rt::guard(&raw mut channel);
        *(this as *mut V8Inspector_ManagedChannel) = V8Inspector_ManagedChannel::new();
        (*this).base.vptr = &raw const DevToolsSession_VTABLE.0.0.slots as *const rt::Table;
        (*this).session_id_ = session_id;
        (*this).context_group_id_ = context_group_id;
        (*this).v8_session_ = shared_ptr::<V8InspectorSession, *mut V8InspectorSession>::__Cr_new_2f63b();
        (*this).channel_ =
            shared_ptr::<V8Inspector_Channel, *mut V8Inspector_Channel>::__Cr_new_T_8c1f9(&raw mut channel);
        (*this).disconnected_ = false;
    }

    /// ManagedChannel implementation.
    pub unsafe fn sendResponse(this: *mut Self, callId: i32, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        if (*this).disconnected_ {
            return;
        }
        let this_1 = (*this).channel_.op_arrow();
        ((**(this_1 as *const *const V8Inspector_Channel_vtable)).sendResponse)(
            this_1,
            callId,
            rt::same_bytes(unique_ptr_StringBuffer::new(&raw mut message)),
        );
    }

    pub unsafe fn sendNotification(this: *mut Self, mut message: unique_ptr_StringBuffer) {
        let _message = rt::guard(&raw mut message);
        if (*this).disconnected_ {
            return;
        }
        let this_1 = (*this).channel_.op_arrow();
        ((**(this_1 as *const *const V8Inspector_Channel_vtable)).sendNotification)(
            this_1,
            rt::same_bytes(unique_ptr_StringBuffer::new(&raw mut message)),
        );
    }

    pub unsafe fn flushProtocolNotifications(this: *mut Self) {}

    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}
}

pub static DevToolsSession_last_session_id_: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DevToolsSession {
    pub base: V8Inspector_ManagedChannel,
    pub session_id_: i32,
    pub context_group_id_: i32,
    pub v8_session_: shared_ptr<V8InspectorSession, *mut V8InspectorSession>,
    pub channel_: shared_ptr<V8Inspector_Channel, *mut V8Inspector_Channel>,
    pub disconnected_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DevToolsSession_vtable {
    pub destroy: unsafe fn(*mut DevToolsSession),
    pub delete: unsafe fn(*mut DevToolsSession),
    pub sendResponse: unsafe fn(*mut DevToolsSession, i32, usize),
    pub sendNotification: unsafe fn(*mut DevToolsSession, usize),
    pub flushProtocolNotifications: unsafe fn(*mut DevToolsSession),
    pub Trace: unsafe fn(*const DevToolsSession, *mut Visitor),
}

pub static DevToolsSession_VTABLE: rt::Const<(rt::VTable<DevToolsSession_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DevToolsSession_vtable {
        destroy: DevToolsSession::dtor,
        delete: |p0| unsafe {
            DevToolsSession::dtor(p0);
            GarbageCollected::<V8Inspector_ManagedChannel>::op_delete(p0 as *mut rt::c_void);
        },
        sendResponse: |p0, p1, p2| unsafe { DevToolsSession::sendResponse(p0, p1, rt::same_bytes(p2)) },
        sendNotification: |p0, p1| unsafe { DevToolsSession::sendNotification(p0, rt::same_bytes(p1)) },
        flushProtocolNotifications: DevToolsSession::flushProtocolNotifications,
        Trace: DevToolsSession::Trace,
    },
},));

impl DevToolsSession {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DevToolsSession_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr::<V8Inspector_Channel, *mut V8Inspector_Channel>::dtor(&raw mut (*this).channel_);
        shared_ptr::<V8InspectorSession, *mut V8InspectorSession>::dtor(&raw mut (*this).v8_session_);
        V8Inspector_ManagedChannel::dtor(this as *mut V8Inspector_ManagedChannel);
    }

    #[inline]
    pub unsafe fn session_id(this: *const Self) -> i32 { (*this).session_id_ }

    #[inline]
    pub unsafe fn context_group_id(this: *const Self) -> i32 { (*this).context_group_id_ }

    #[inline]
    pub unsafe fn v8_session(this: *const Self) -> *mut V8InspectorSession {
        rt::check!((*this).v8_session_.__Cr_to_bool_const_8afed(), V8_Fatal, c"v8_session_");
        (*this).v8_session_.get()
    }
}

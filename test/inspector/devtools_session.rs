// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/devtools-session.cc, test/inspector/devtools-session.h

use crate::include::cppgc::allocation::make_garbage_collected_allocation_handle_7;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_inspector::{
    ClientTrustLevel, ManagedChannel, SessionPauseState, StringBuffer, StringView, V8EmbedderState, V8Inspector,
    V8InspectorChannel, V8InspectorSession,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::SealHandleScope;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::src::base::logging::v8_fatal;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DevToolsSession {
    pub base: ManagedChannel,
    pub session_id: i32,
    pub context_group_id: i32,
    pub v8_session: shared_ptr<V8InspectorSession>,
    pub channel: shared_ptr<V8InspectorChannel>,
    pub disconnected: bool,
}

impl DevToolsSession {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const DevToolsSessionVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DEV_TOOLS_SESSION_VTABLE);
        <shared_ptr<V8InspectorChannel>>::destroy(&raw mut (*this).channel);
        <shared_ptr<V8InspectorSession>>::destroy(&raw mut (*this).v8_session);
        ManagedChannel::destroy(this as *mut ManagedChannel);
    }

    #[inline]
    pub unsafe fn session_id(this: *const Self) -> i32 { (*this).session_id }

    #[inline]
    pub unsafe fn context_group_id(this: *const Self) -> i32 { (*this).context_group_id }

    #[inline]
    pub unsafe fn v8_session(this: *const Self) -> *mut V8InspectorSession {
        rt::check!((*this).v8_session.to_bool(), v8_fatal, c"v8_session_");
        (*this).v8_session.get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DevToolsSessionVtable {
    pub destroy: unsafe fn(*mut DevToolsSession),
    pub delete: unsafe fn(*mut DevToolsSession),
    pub send_response: unsafe fn(*mut DevToolsSession, i32, usize),
    pub send_notification: unsafe fn(*mut DevToolsSession, usize),
    pub flush_protocol_notifications: unsafe fn(*mut DevToolsSession),
    pub trace: unsafe fn(*const DevToolsSession, *mut Visitor),
}

pub static DEV_TOOLS_SESSION_VTABLE: rt::Const<(rt::VTable<DevToolsSessionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DevToolsSessionVtable {
        destroy: DevToolsSession::destroy,
        delete: |p0| unsafe {
            DevToolsSession::destroy(p0);
            GarbageCollected::<ManagedChannel>::operator_delete(p0 as *mut rt::c_void);
        },
        send_response: |p0, p1, p2| unsafe { DevToolsSession::send_response(p0, p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { DevToolsSession::send_notification(p0, rt::same_bytes(p1)) },
        flush_protocol_notifications: DevToolsSession::flush_protocol_notifications,
        trace: DevToolsSession::trace,
    },
},));

rt::forward!(DevToolsSession as DynDestroy: dyn_destroy(this: *mut Self) = Self::dyn_destroy);

impl DevToolsSession {
    pub unsafe fn connect(
        isolate: *mut Isolate,
        inspector: *mut V8Inspector,
        mut context_group_id: i32,
        state: *const StringView,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
        mut channel: shared_ptr<V8InspectorChannel>,
        embedder_state: *mut V8EmbedderState,
    ) -> *mut Self {
        let _channel = rt::guard(&raw mut channel);
        rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
        let session = make_garbage_collected_allocation_handle_7::<
            i32,
            i32,
            shared_ptr<V8InspectorChannel>,
            Self,
            *mut i32,
            shared_ptr<V8InspectorChannel>,
        >(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
            {
                *LAST_SESSION_ID.p() = (*LAST_SESSION_ID.p()).wrapping_add(1);
                LAST_SESSION_ID.p()
            },
            &raw mut context_group_id,
            &raw mut channel,
        );
        <shared_ptr<V8InspectorSession>>::assign_move(
            &raw mut (*session).v8_session,
            &mut rt::scoped(V8InspectorImpl::connect_shared_managed_channel(
                inspector as *mut V8InspectorImpl,
                context_group_id,
                session as *mut ManagedChannel,
                *state,
                client_trust_level,
                pause_state,
                &mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0,
            ))
            .0,
        );
        session
    }

    pub unsafe fn disconnect(this: *mut Self) {
        rt::check!((*this).v8_session.to_bool(), v8_fatal, c"v8_session_");
        <shared_ptr<V8InspectorSession>>::reset(&raw mut (*this).v8_session);
        (*this).disconnected = true;
    }

    pub unsafe fn construct(
        this: *mut Self,
        session_id: i32,
        context_group_id: i32,
        mut channel: shared_ptr<V8InspectorChannel>,
    ) {
        let _channel = rt::guard(&raw mut channel);
        *(this as *mut ManagedChannel) = ManagedChannel::new();
        (*this).base.vptr = rt::table!(DEV_TOOLS_SESSION_VTABLE);
        (*this).session_id = session_id;
        (*this).context_group_id = context_group_id;
        (*this).v8_session = <shared_ptr<V8InspectorSession>>::new();
        (*this).channel = <shared_ptr<V8InspectorChannel>>::new_move(&raw mut channel);
        (*this).disconnected = false;
    }

    /// ManagedChannel implementation.
    pub unsafe fn send_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        if (*this).disconnected {
            return;
        }
        V8InspectorChannel::send_response(
            (*this).channel.arrow(),
            call_id,
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message),
        );
    }

    pub unsafe fn send_notification(
        this: *mut Self,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(&raw mut message);
        if (*this).disconnected {
            return;
        }
        V8InspectorChannel::send_notification(
            (*this).channel.arrow(),
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::new_move(&raw mut message),
        );
    }

    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}

    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}
}

pub static LAST_SESSION_ID: rt::Global<i32> = rt::Global::new(0);

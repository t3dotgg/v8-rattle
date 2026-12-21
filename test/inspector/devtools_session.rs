// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/devtools-session.cc, test/inspector/devtools-session.h

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected_3;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_inspector::{
    ClientTrustLevel, ManagedChannel, SessionPauseState, StringBuffer, StringView, V8EmbedderState, V8Inspector,
    V8InspectorChannel, V8InspectorSession,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::SealHandleScope;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::src::base::logging::check_5;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(DevToolsSession, base: ManagedChannel);

impl DevToolsSession {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<DevToolsSessionVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEV_TOOLS_SESSION_VTABLE));
        self.channel.destroy();
        self.v8_session.destroy();
        ManagedChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn session_id(&self) -> i32 { self.session_id }

    #[inline]
    pub unsafe fn context_group_id(&self) -> i32 { self.context_group_id }

    #[inline]
    pub unsafe fn v8_session(&self) -> Ptr<V8InspectorSession> {
        check_5!(self.v8_session, c"v8_session_");
        self.v8_session.get()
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
    type_info: ptr::null(),
    slots: DevToolsSessionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<ManagedChannel>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_response: |p0, p1, p2| unsafe { (*p0).send_response(p1, rt::same_bytes(p2)) },
        send_notification: |p0, p1| unsafe { (*p0).send_notification(rt::same_bytes(p1)) },
        flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

impl DevToolsSession {
    pub unsafe fn connect(
        isolate: Ptr<Isolate>,
        inspector: Ptr<V8Inspector>,
        mut context_group_id: i32,
        state: Ptr<StringView>,
        client_trust_level: ClientTrustLevel,
        pause_state: SessionPauseState,
        mut channel: shared_ptr<V8InspectorChannel>,
        embedder_state: Ptr<V8EmbedderState>,
    ) -> Ptr<Self> {
        let _channel = rt::guard(channel.p());
        rt::object!(seal_handle_scope = SealHandleScope::construct(isolate));
        let session = make_garbage_collected_3::<Self, Ptr<i32>, shared_ptr<V8InspectorChannel>, i32, _, _>(
            isolate.get_cpp_heap().get_allocation_handle(),
            {
                *LAST_SESSION_ID.p().m() = (*LAST_SESSION_ID.p()).wrapping_add(1);
                LAST_SESSION_ID.p()
            },
            context_group_id.p(),
            channel.p(),
        );
        session.v8_session.assign_move(Ptr::to(
            &mut rt::scoped(inspector.cast::<V8InspectorImpl>().connect_shared_managed_channel(
                context_group_id,
                session.cast(),
                *state,
                client_trust_level,
                pause_state,
                Ptr::to(&mut rt::scoped(V8EmbedderState::new_move(embedder_state)).0),
            ))
            .0,
        ));
        session
    }

    pub unsafe fn disconnect(&self) {
        check_5!(self.v8_session, c"v8_session_");
        self.v8_session.reset();
        self.m().disconnected = true;
    }

    pub unsafe fn construct(
        &self,
        session_id: i32,
        context_group_id: i32,
        mut channel: shared_ptr<V8InspectorChannel>,
    ) {
        let _channel = rt::guard(channel.p());
        *self.p().cast::<ManagedChannel>().m() = ManagedChannel::new();
        self.m().vptr = Ptr::new(rt::table!(DEV_TOOLS_SESSION_VTABLE));
        self.m().session_id = session_id;
        self.m().context_group_id = context_group_id;
        self.m().v8_session = <shared_ptr<V8InspectorSession>>::new();
        self.m().channel = shared_ptr::new_move(channel.p());
        self.m().disconnected = false;
    }

    /// ManagedChannel implementation.
    pub unsafe fn send_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) {
        let _message = rt::guard(message.p());
        if self.disconnected {
            return;
        }
        self.channel.send_response(call_id, unique_ptr::new_move(message.p()));
    }

    pub unsafe fn send_notification(&self, mut message: unique_ptr<StringBuffer, default_delete<StringBuffer>>) {
        let _message = rt::guard(message.p());
        if self.disconnected {
            return;
        }
        self.channel.send_notification(unique_ptr::new_move(message.p()));
    }

    pub unsafe fn flush_protocol_notifications(&self) {}

    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}
}

rt::forward!(DevToolsSession as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

pub static LAST_SESSION_ID: rt::Global<i32> = rt::Global::new(0);

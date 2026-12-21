// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-agent-impl.cc, src/inspector/v8-console-agent-impl.h

use std::ptr;
use crate::gen_::src::inspector::protocol::Console::{Backend, Frontend};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8MessageOrigin};
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleAgentImpl {
    pub base: Backend,
    pub m_session: Ptr<V8InspectorSessionImpl>,
    pub m_state: Ptr<DictionaryValue>,
    pub m_frontend: Frontend,
    pub m_enabled: bool,
}

rt::derives!(V8ConsoleAgentImpl, base: Backend);

impl V8ConsoleAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8ConsoleAgentImplVtable>>()).delete)(self.p().raw()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleAgentImplVtable {
    pub destroy: unsafe fn(*mut V8ConsoleAgentImpl),
    pub delete: unsafe fn(*mut V8ConsoleAgentImpl),
    pub clear_messages: unsafe fn(*mut DispatchResponse, *mut V8ConsoleAgentImpl),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8ConsoleAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8ConsoleAgentImpl),
}

pub static V8_CONSOLE_AGENT_IMPL_VTABLE: rt::Const<(rt::VTable<V8ConsoleAgentImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: V8ConsoleAgentImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            clear_messages: |p0, p1| unsafe { (*p1).clear_messages(Ptr::new(p0)) },
            disable: |p0, p1| unsafe { (*p1).disable(Ptr::new(p0)) },
            enable: |p0, p1| unsafe { (*p1).enable(Ptr::new(p0)) },
        },
    },));

pub static CONSOLE_ENABLED: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"consoleEnabled"));

impl V8ConsoleAgentImpl {
    pub unsafe fn construct(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        frontend_channel: Ptr<FrontendChannel>,
        state: Ptr<DictionaryValue>,
    ) {
        *self.p().cast::<Backend>().m() = Backend::new();
        self.m().vptr = Ptr::new(rt::table!(V8_CONSOLE_AGENT_IMPL_VTABLE));
        self.m().m_session = session;
        self.m().m_state = state;
        self.m().m_frontend = Frontend::new(frontend_channel);
        self.m().m_enabled = false;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_CONSOLE_AGENT_IMPL_VTABLE));
        Backend::destroy(self);
    }

    pub unsafe fn enable(&self, ret: Ptr<DispatchResponse>) {
        if self.m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(CONSOLE_ENABLED.p().cast());
                    t.live()
                },
                true,
            );
        }
        self.m().m_enabled = true;
        self.report_all_messages();
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(&self, ret: Ptr<DispatchResponse>) {
        if !self.m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            self.m_state.set_boolean(
                {
                    t.p().construct_from_str(CONSOLE_ENABLED.p().cast());
                    t.live()
                },
                false,
            );
        }
        self.m().m_enabled = false;
        DispatchResponse::success(ret);
    }

    pub unsafe fn clear_messages(&self, ret: Ptr<DispatchResponse>) { DispatchResponse::success(ret); }

    pub unsafe fn restore(&self) {
        if {
            rt::temp!(t, String16);
            !self.m_state.boolean_property(
                {
                    t.p().construct_from_str(CONSOLE_ENABLED.p().cast());
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        rt::temp!(t, DispatchResponse);
        self.enable(t.p());
        t.live();
    }

    pub unsafe fn message_added(&self, message: Ptr<V8ConsoleMessage>) {
        if self.m_enabled {
            self.report_message(message, true);
        }
    }

    pub unsafe fn enabled(&self) -> bool { self.m_enabled }

    pub unsafe fn report_all_messages(&self) {
        let storage = self.m_session.inspector().ensure_console_message_storage(self.m_session.context_group_id());
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = storage.messages().size();
        let storage_id = storage.id();
        for i in 0..size {
            let inspector_storage =
                self.m_session.inspector().console_message_storage(self.m_session.context_group_id());
            if inspector_storage.is_null() || inspector_storage.id() != storage_id {
                break;
            }
            if i >= storage.messages().size() {
                break;
            }
            rt::object!(message = V8ConsoleMessage::construct_copy((*storage.messages().index::<64>(i)).deref()));
            if !matches!(message.origin(), V8MessageOrigin::Console) {
                continue;
            }
            if !self.report_message(message, false) {
                break;
            }
        }
    }

    pub unsafe fn report_message(&self, message: Ptr<V8ConsoleMessage>, generate_preview: bool) -> bool {
        rt::dcheck!(matches!(message.origin(), V8MessageOrigin::Console));
        message.report_to_frontend(self.m_frontend.p());
        self.m_frontend.flush();
        self.m_session.inspector().has_console_message_storage(self.m_session.context_group_id())
    }
}

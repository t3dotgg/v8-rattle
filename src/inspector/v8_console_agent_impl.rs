// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-agent-impl.cc, src/inspector/v8-console-agent-impl.h

use crate::gen_::src::inspector::protocol::Console::{Backend, Frontend};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::lib::__memory::unique_ptr::unique_ptr_V8ConsoleMessage;
use crate::lib::deque::__Cr_deque_04573;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage, v8_message_origin};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

pub static consoleEnabled: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"consoleEnabled"));

impl V8ConsoleAgentImpl {
    pub unsafe fn ctor(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontendChannel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = &raw const V8ConsoleAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).m_session = session;
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontendChannel);
        (*this).m_enabled = false;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const V8ConsoleAgentImpl_VTABLE.0.0.slots as *const rt::Table;
        Backend::dtor(this as *mut Backend);
    }

    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            DispatchResponse::Success(ret);
            return;
        }
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), consoleEnabled.p() as *const i8);
                    t_1.live()
                },
                true,
            );
        }
        (*this).m_enabled = true;
        Self::reportAllMessages(this);
        DispatchResponse::Success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            DispatchResponse::Success(ret);
            return;
        }
        {
            rt::temp!(t_1, String16);
            DictionaryValue::setBoolean(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), consoleEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            );
        }
        (*this).m_enabled = false;
        DispatchResponse::Success(ret);
    }

    pub unsafe fn clearMessages(ret: *mut DispatchResponse, this: *mut Self) { DispatchResponse::Success(ret); }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t_1, String16);
            !DictionaryValue::booleanProperty(
                (*this).m_state,
                {
                    String16::ctor_i8_ptr(t_1.p(), consoleEnabled.p() as *const i8);
                    t_1.live()
                },
                false,
            )
        } {
            return;
        }
        {
            rt::temp!(t_2, DispatchResponse);
            Self::enable(t_2.p(), this);
            t_2.live();
        }
    }

    pub unsafe fn messageAdded(this: *mut Self, message: *mut V8ConsoleMessage) {
        if (*this).m_enabled {
            Self::reportMessage(this, message, true);
        }
    }

    pub unsafe fn enabled(this: *mut Self) -> bool { (*this).m_enabled }

    pub unsafe fn reportAllMessages(this: *mut Self) {
        let storage = V8InspectorImpl::ensureConsoleMessageStorage(
            V8InspectorSessionImpl::inspector((*this).m_session),
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        );
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::size(V8ConsoleMessageStorage::messages(storage));
        let storageId = V8ConsoleMessageStorage::id(storage);
        for i in 0..size {
            let inspectorStorage = V8InspectorImpl::consoleMessageStorage(
                V8InspectorSessionImpl::inspector((*this).m_session),
                V8InspectorSessionImpl::contextGroupId((*this).m_session),
            );
            if inspectorStorage.is_null() || V8ConsoleMessageStorage::id(inspectorStorage) != storageId {
                break;
            }
            if i >= __Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::size(V8ConsoleMessageStorage::messages(storage)) {
                break;
            }
            rt::local!(message, V8ConsoleMessage);
            V8ConsoleMessage::ctor(
                message,
                (*__Cr_deque_04573::<unique_ptr_V8ConsoleMessage>::op_index_const::<64>(
                    V8ConsoleMessageStorage::messages(storage),
                    i,
                ))
                .op_deref(),
            );
            let _message = rt::guard(message);
            if V8ConsoleMessage::origin(message) != v8_message_origin::kConsole {
                continue;
            }
            if !Self::reportMessage(this, message, false) {
                break;
            }
        }
    }

    pub unsafe fn reportMessage(this: *mut Self, message: *mut V8ConsoleMessage, generatePreview: bool) -> bool {
        V8ConsoleMessage::reportToFrontend(message, &raw mut (*this).m_frontend);
        Frontend::flush(&raw mut (*this).m_frontend);
        V8InspectorImpl::hasConsoleMessageStorage(
            V8InspectorSessionImpl::inspector((*this).m_session),
            V8InspectorSessionImpl::contextGroupId((*this).m_session),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_enabled: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleAgentImpl_vtable {
    pub destroy: unsafe fn(*mut V8ConsoleAgentImpl),
    pub delete: unsafe fn(*mut V8ConsoleAgentImpl),
    pub clearMessages: unsafe fn(*mut DispatchResponse, *mut V8ConsoleAgentImpl),
    pub disable: unsafe fn(*mut DispatchResponse, *mut V8ConsoleAgentImpl),
    pub enable: unsafe fn(*mut DispatchResponse, *mut V8ConsoleAgentImpl),
}

pub static V8ConsoleAgentImpl_VTABLE: rt::Const<(rt::VTable<V8ConsoleAgentImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8ConsoleAgentImpl_vtable {
            destroy: V8ConsoleAgentImpl::dtor,
            delete: |p0| unsafe {
                V8ConsoleAgentImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            clearMessages: V8ConsoleAgentImpl::clearMessages,
            disable: V8ConsoleAgentImpl::disable,
            enable: V8ConsoleAgentImpl::enable,
        },
    },));

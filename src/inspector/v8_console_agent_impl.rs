// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-agent-impl.cc, src/inspector/v8-console-agent-impl.h

use crate::gen_::src::inspector::protocol::Console::{Backend, Frontend};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::lib::deque::deque;
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::{V8ConsoleMessage, V8ConsoleMessageStorage, V8MessageOrigin};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleAgentImpl {
    pub base: Backend,
    pub m_session: *mut V8InspectorSessionImpl,
    pub m_state: *mut DictionaryValue,
    pub m_frontend: Frontend,
    pub m_enabled: bool,
}

impl V8ConsoleAgentImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8ConsoleAgentImplVtable)).delete)(this) }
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
        type_info: std::ptr::null(),
        slots: V8ConsoleAgentImplVtable {
            destroy: V8ConsoleAgentImpl::destroy,
            delete: |p0| unsafe {
                V8ConsoleAgentImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            clear_messages: V8ConsoleAgentImpl::clear_messages,
            disable: V8ConsoleAgentImpl::disable,
            enable: V8ConsoleAgentImpl::enable,
        },
    },));

rt::forward!(V8ConsoleAgentImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub static CONSOLE_ENABLED: rt::Const<[i8; 15]> = rt::Const::new(rt::chars(b"consoleEnabled"));

impl V8ConsoleAgentImpl {
    pub unsafe fn construct(
        this: *mut Self,
        session: *mut V8InspectorSessionImpl,
        frontend_channel: *mut FrontendChannel,
        state: *mut DictionaryValue,
    ) {
        *(this as *mut Backend) = Backend::new();
        (*this).base.vptr = rt::table!(V8_CONSOLE_AGENT_IMPL_VTABLE);
        (*this).m_session = session;
        (*this).m_state = state;
        (*this).m_frontend = Frontend::new(frontend_channel);
        (*this).m_enabled = false;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(V8_CONSOLE_AGENT_IMPL_VTABLE);
        Backend::destroy(this as *mut Backend);
    }

    pub unsafe fn enable(ret: *mut DispatchResponse, this: *mut Self) {
        if (*this).m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), CONSOLE_ENABLED.p() as *const i8);
                    t.live()
                },
                true,
            );
        }
        (*this).m_enabled = true;
        Self::report_all_messages(this);
        DispatchResponse::success(ret);
    }

    pub unsafe fn disable(ret: *mut DispatchResponse, this: *mut Self) {
        if !(*this).m_enabled {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), CONSOLE_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            );
        }
        (*this).m_enabled = false;
        DispatchResponse::success(ret);
    }

    pub unsafe fn clear_messages(ret: *mut DispatchResponse, this: *mut Self) { DispatchResponse::success(ret); }

    pub unsafe fn restore(this: *mut Self) {
        if {
            rt::temp!(t, String16);
            !DictionaryValue::boolean_property(
                (*this).m_state,
                {
                    String16::construct_from_str(t.p(), CONSOLE_ENABLED.p() as *const i8);
                    t.live()
                },
                false,
            )
        } {
            return;
        }
        {
            rt::temp!(t, DispatchResponse);
            Self::enable(t.p(), this);
            t.live();
        }
    }

    pub unsafe fn message_added(this: *mut Self, message: *mut V8ConsoleMessage) {
        if (*this).m_enabled {
            Self::report_message(this, message, true);
        }
    }

    pub unsafe fn enabled(this: *mut Self) -> bool { (*this).m_enabled }

    pub unsafe fn report_all_messages(this: *mut Self) {
        let storage = V8InspectorImpl::ensure_console_message_storage(
            V8InspectorSessionImpl::inspector((*this).m_session),
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        );
        // The message queue can be cleared by a getter during message formatting.
        // Make a copy of the message to avoid a UAF.
        // Also, the storage itself can be destroyed and recreated, so re-fetch the
        // storage on each iteration.
        let size = deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::size(
            V8ConsoleMessageStorage::messages(storage),
        );
        let storage_id = V8ConsoleMessageStorage::id(storage);
        for i in 0..size {
            let inspector_storage = V8InspectorImpl::console_message_storage(
                V8InspectorSessionImpl::inspector((*this).m_session),
                V8InspectorSessionImpl::context_group_id((*this).m_session),
            );
            if inspector_storage.is_null() || V8ConsoleMessageStorage::id(inspector_storage) != storage_id {
                break;
            }
            if i >= deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::size(
                V8ConsoleMessageStorage::messages(storage),
            ) {
                break;
            }
            rt::object!(
                message = V8ConsoleMessage::construct_copy(
                    (*deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::index::<64>(
                        V8ConsoleMessageStorage::messages(storage),
                        i
                    ))
                    .deref()
                )
            );
            if !matches!(V8ConsoleMessage::origin(message), V8MessageOrigin::Console) {
                continue;
            }
            if !Self::report_message(this, message, false) {
                break;
            }
        }
    }

    pub unsafe fn report_message(this: *mut Self, message: *mut V8ConsoleMessage, generate_preview: bool) -> bool {
        V8ConsoleMessage::report_to_frontend(message, &raw mut (*this).m_frontend);
        Frontend::flush(&raw mut (*this).m_frontend);
        V8InspectorImpl::has_console_message_storage(
            V8InspectorSessionImpl::inspector((*this).m_session),
            V8InspectorSessionImpl::context_group_id((*this).m_session),
        )
    }
}

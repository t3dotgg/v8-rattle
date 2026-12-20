// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-inspector-session-impl.cc, src/inspector/v8-inspector-session-impl.h

use crate::gen_::include::inspector::Debugger::SearchMatch;
use crate::gen_::include::inspector::Runtime::RemoteObject;
use crate::gen_::include::inspector::Schema::Domain;
use crate::gen_::src::inspector::protocol::{Console, Debugger, HeapProfiler, Profiler, Protocol, Runtime, Schema};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{Backend, COMMAND_PREFIX, DOMAIN_NAME, Dispatcher, METAINFO_VERSION};
use crate::gen_::src::inspector::protocol::Schema::DomainBuilder;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    ClientTrustLevel, EvaluateResult, EvaluateResultResultType, ManagedChannel, StringBuffer, StringView,
    V8ContextInfo, V8EmbedderState, V8InspectorSession, V8InspectorSessionInspectable, V8URLBreakpoint,
};
use crate::include::v8_isolate::{AllowJavascriptExecutionScope, IsolateScope};
use crate::include::v8_local_handle::{EscapableHandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::functional::{__policy_storage, function, function_28};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr, weak_ptr};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_108_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithArgs;
use crate::lib::vector::{
    VectorDomain, VectorDomain_2, VectorLocationRange, VectorSearchMatch, VectorSearchMatch_2,
    VectorV8InspectorSessionInspectable, vector,
};
use crate::src::base::logging::check;
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::{EvaluateGlobalMode, evaluate_global};
use crate::src::inspector::injected_script::{
    InjectedScript, InjectedScriptContextScope, InjectedScriptScope, PromiseHandlerTracker,
};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::remote_object_id::{RemoteObjectId, RemoteObjectIdBase};
use crate::src::inspector::search_util::search_in_text_by_lines_impl;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{
    string_buffer_from, string_buffer_from_u8, string_view_starts_with, to_string16, to_v8_string_string_view,
};
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_debugger_barrier::V8DebuggerBarrier;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_schema_agent_impl::V8SchemaAgentImpl;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, UberDispatcher, create_error_notification, create_error_response,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::{FrontendChannel, FrontendChannelVtable};
use crate::third_party::inspector_protocol::crdtp::json::{
    convert_cbor_to_json, convert_json_to_cbor, convert_json_to_cbor_u16,
};
use crate::third_party::inspector_protocol::crdtp::protocol_core::ProtocolObject;
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::span_from_vector;
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl {
    pub base_v8_inspector_session: V8InspectorSession,
    pub base_frontend_channel: FrontendChannel,
    pub m_context_group_id: i32,
    pub m_session_id: i32,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_channel: BasicPersistent<ManagedChannel, StrongPersistentPolicy>,
    pub m_custom_object_formatter_enabled: bool,
    pub m_dispatcher: UberDispatcher,
    pub m_state: unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    pub m_runtime_agent: unique_ptr<V8RuntimeAgentImpl, default_delete<V8RuntimeAgentImpl>>,
    pub m_debugger_agent: unique_ptr<V8DebuggerAgentImpl, default_delete<V8DebuggerAgentImpl>>,
    pub m_heap_profiler_agent: unique_ptr<V8HeapProfilerAgentImpl, default_delete<V8HeapProfilerAgentImpl>>,
    pub m_profiler_agent: unique_ptr<V8ProfilerAgentImpl, default_delete<V8ProfilerAgentImpl>>,
    pub m_console_agent: unique_ptr<V8ConsoleAgentImpl, default_delete<V8ConsoleAgentImpl>>,
    pub m_schema_agent: unique_ptr<V8SchemaAgentImpl, default_delete<V8SchemaAgentImpl>>,
    pub m_inspected_objects: VectorV8InspectorSessionInspectable,
    pub use_binary_protocol: bool,
    pub m_client_trust_level: ClientTrustLevel,
    pub m_weak_this: weak_ptr<V8InspectorSessionImpl>,
}

/// Turns the weakThis reference into a strong one so nested run loops or
/// synchronous session detachment (e.g., during JS re-entrancy) cannot fully
/// deconstruct the V8 session until any active call (such as
/// dispatchProtocolMessage or forEachSession) fully unwinds from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeepSessionAliveScope {
    pub m_this: shared_ptr<V8InspectorSessionImpl>,
}

impl KeepSessionAliveScope {
    #[inline]
    pub unsafe fn new(session: *const V8InspectorSessionImpl) -> Self {
        Self { m_this: weak_ptr::<V8InspectorSessionImpl>::lock(&raw const (*session).m_weak_this) }
    }
}

impl rt::Destroy for KeepSessionAliveScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeepSessionAliveScope) { KeepSessionAliveScope::destroy(this) }
}

impl V8InspectorSessionImpl {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const V8InspectorSessionImplVtable)).delete)(this) }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }

    #[inline]
    pub unsafe fn console_agent(this: *mut Self) -> *mut V8ConsoleAgentImpl { (*this).m_console_agent.get() }

    #[inline]
    pub unsafe fn debugger_agent(this: *mut Self) -> *mut V8DebuggerAgentImpl { (*this).m_debugger_agent.get() }

    #[inline]
    pub unsafe fn profiler_agent(this: *mut Self) -> *mut V8ProfilerAgentImpl { (*this).m_profiler_agent.get() }

    #[inline]
    pub unsafe fn runtime_agent(this: *mut Self) -> *mut V8RuntimeAgentImpl { (*this).m_runtime_agent.get() }

    #[inline]
    pub unsafe fn heap_profiler_agent(this: *mut Self) -> *mut V8HeapProfilerAgentImpl {
        (*this).m_heap_profiler_agent.get()
    }

    #[inline]
    pub unsafe fn context_group_id(this: *const Self) -> i32 { (*this).m_context_group_id }

    #[inline]
    pub unsafe fn session_id(this: *const Self) -> i32 { (*this).m_session_id }
}

impl KeepSessionAliveScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<V8InspectorSessionImpl>>::destroy(&raw mut (*this).m_this); }
}

impl V8InspectorSessionImpl {
    pub const INSPECTED_OBJECT_BUFFER_SIZE: u32 = 5;

    #[inline]
    pub unsafe fn client_trust_level(this: *const Self) -> ClientTrustLevel { (*this).m_client_trust_level }

    #[inline]
    pub unsafe fn set_weak_this(this: *mut Self, mut weak_this: weak_ptr<Self>) {
        let _weak_this = rt::guard(&raw mut weak_this);
        weak_ptr::<Self>::assign_move(&raw mut (*this).m_weak_this, &raw mut weak_this);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImplVtable {
    pub destroy: unsafe fn(*mut V8InspectorSessionImpl),
    pub delete: unsafe fn(*mut V8InspectorSessionImpl),
    pub add_inspected_object: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub dispatch_protocol_message: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub state: unsafe fn(*mut vector<u8, allocator<u8>>, *mut V8InspectorSessionImpl),
    pub supported_domains: unsafe fn(*mut VectorDomain, *mut V8InspectorSessionImpl),
    pub schedule_pause_on_next_statement: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub cancel_pause_on_next_statement: unsafe fn(*mut V8InspectorSessionImpl),
    pub break_program: unsafe fn(*mut V8InspectorSessionImpl, StringView, StringView),
    pub set_skip_all_pauses: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub set_skip_all_pauses_for_internal_use: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub resume: unsafe fn(*mut V8InspectorSessionImpl, bool),
    pub step_over: unsafe fn(*mut V8InspectorSessionImpl),
    pub search_in_text_by_lines:
        unsafe fn(*mut VectorSearchMatch, *mut V8InspectorSessionImpl, StringView, StringView, bool, bool),
    pub wrap_object: unsafe fn(
        *mut V8InspectorSessionImpl,
        usize,
        usize,
        StringView,
        bool,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>>,
    pub unwrap_object: unsafe fn(
        *mut V8InspectorSessionImpl,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        StringView,
        *mut Local<Value>,
        *mut Local<Context>,
        *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool,
    pub release_object_group: unsafe fn(*mut V8InspectorSessionImpl, StringView),
    pub trigger_precise_coverage_delta_update: unsafe fn(*mut V8InspectorSessionImpl, StringView),
    pub evaluate: unsafe fn(*mut V8InspectorSessionImpl, usize, StringView, bool) -> EvaluateResult,
    pub stop: unsafe fn(*mut V8InspectorSessionImpl),
    pub send_protocol_response: unsafe fn(*mut V8InspectorSessionImpl, i32, usize),
    pub send_protocol_notification: unsafe fn(*mut V8InspectorSessionImpl, usize),
    pub flush_protocol_notifications: unsafe fn(*mut V8InspectorSessionImpl),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_INSPECTOR_SESSION_IMPL_VTABLE: rt::Const<(
    rt::VTable<V8InspectorSessionImplVtable>,
    rt::VTable<FrontendChannelVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: V8InspectorSessionImplVtable {
            destroy: V8InspectorSessionImpl::destroy,
            delete: |p0| unsafe {
                V8InspectorSessionImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            add_inspected_object: |p0, p1| unsafe {
                V8InspectorSessionImpl::add_inspected_object(p0, rt::same_bytes(p1))
            },
            dispatch_protocol_message: V8InspectorSessionImpl::dispatch_protocol_message,
            state: V8InspectorSessionImpl::state,
            supported_domains: V8InspectorSessionImpl::supported_domains,
            schedule_pause_on_next_statement: V8InspectorSessionImpl::schedule_pause_on_next_statement,
            cancel_pause_on_next_statement: V8InspectorSessionImpl::cancel_pause_on_next_statement,
            break_program: V8InspectorSessionImpl::break_program,
            set_skip_all_pauses: V8InspectorSessionImpl::set_skip_all_pauses,
            set_skip_all_pauses_for_internal_use: V8InspectorSessionImpl::set_skip_all_pauses_for_internal_use,
            resume: V8InspectorSessionImpl::resume,
            step_over: V8InspectorSessionImpl::step_over,
            search_in_text_by_lines: V8InspectorSessionImpl::search_in_text_by_lines,
            wrap_object: |p0, p1, p2, p3, p4| unsafe {
                V8InspectorSessionImpl::wrap_object(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
            },
            unwrap_object: V8InspectorSessionImpl::unwrap_object_string_buffer,
            release_object_group: V8InspectorSessionImpl::release_object_group,
            trigger_precise_coverage_delta_update: V8InspectorSessionImpl::trigger_precise_coverage_delta_update,
            evaluate: |p0, p1, p2, p3| unsafe { V8InspectorSessionImpl::evaluate(p0, rt::same_bytes(p1), p2, p3) },
            stop: V8InspectorSessionImpl::stop,
            send_protocol_response: |p0, p1, p2| unsafe {
                V8InspectorSessionImpl::send_protocol_response(p0, p1, rt::same_bytes(p2))
            },
            send_protocol_notification: |p0, p1| unsafe {
                V8InspectorSessionImpl::send_protocol_notification(p0, rt::same_bytes(p1))
            },
            flush_protocol_notifications: V8InspectorSessionImpl::flush_protocol_notifications,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(V8InspectorSessionImpl, base_frontend_channel) as isize),
        type_info: std::ptr::null(),
        slots: FrontendChannelVtable {
            destroy: |p0| unsafe {
                V8InspectorSessionImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                )
            },
            delete: |p0| unsafe {
                V8InspectorSessionImpl::destroy(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel)) as *mut rt::c_void
                );
            },
            send_protocol_response: |p0, p1, p2| unsafe {
                V8InspectorSessionImpl::send_protocol_response(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                    p1,
                    rt::same_bytes(p2),
                )
            },
            send_protocol_notification: |p0, p1| unsafe {
                V8InspectorSessionImpl::send_protocol_notification(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                    rt::same_bytes(p1),
                )
            },
            flush_protocol_notifications: |p0| unsafe {
                V8InspectorSessionImpl::flush_protocol_notifications(
                    (p0 as *mut u8).sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        as *mut V8InspectorSessionImpl,
                )
            },
        },
    },
));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8InspectorSessionImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn is_cbor_message(msg: StringView) -> bool {
    if !StringView::is8_bit(&raw const msg) || StringView::length(&raw const msg) < 3 {
        return false;
    }
    let bytes = StringView::characters8(&raw const msg);
    *bytes.add(0) == 0xd8 && (*bytes.add(1) == 0x5a || (*bytes.add(1) == 0x18 && *bytes.add(2) == 0x5a))
}

pub unsafe fn convert_to_cbor(state: StringView, cbor: *mut vector<u8, allocator<u8>>) -> Status {
    if StringView::is8_bit(&raw const state) {
        convert_json_to_cbor(
            span::<u8, *const u8>::with_first(
                StringView::characters8(&raw const state),
                StringView::length(&raw const state),
            ),
            cbor,
        )
    } else {
        convert_json_to_cbor_u16(
            span::<u16, *const u16>::with_first(
                StringView::characters16(&raw const state),
                StringView::length(&raw const state),
            ),
            cbor,
        )
    }
}

pub unsafe fn parse_state(state: StringView) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
    rt::scoped!(vector<u8, allocator<u8>>, converted = vector::<u8, allocator<u8>>::new());
    let mut cbor = span::<u8, *const u8>::new();
    if is_cbor_message(state) {
        cbor = span::<u8, *const u8>::with_first(
            StringView::characters8(&raw const state),
            StringView::length(&raw const state),
        );
    } else if convert_to_cbor(state, &raw mut converted).ok() {
        cbor = span_from_vector::<u8>(&raw const converted);
    }
    if !cbor.empty() {
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, value = Protocol::Value::parse_binary(cbor.data(), cbor.size()));
        let mut dictionary_value = DictionaryValue::cast_unique_ptr(unique_ptr::<
            Protocol::Value,
            default_delete<Protocol::Value>,
        >::new_move(&raw mut value));
        let _dictionary_value = rt::guard(&raw mut dictionary_value);
        if dictionary_value.to_bool() {
            core::mem::forget(_dictionary_value);
            return dictionary_value;
        }
    }
    DictionaryValue::create()
}

impl V8InspectorSession {
    /// Dispatching protocol messages.
    pub unsafe fn can_dispatch_method(method: StringView) -> bool {
        string_view_starts_with(&raw const method, COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Debugger::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Profiler::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, HeapProfiler::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Console::COMMAND_PREFIX.p() as *const i8)
            || string_view_starts_with(&raw const method, Schema::COMMAND_PREFIX.p() as *const i8)
    }
}

impl V8ContextInfo {
    pub unsafe fn execution_context_id(context: Local<Context>) -> i32 {
        InspectedContext::context_id_with_context(context)
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn create(
        inspector: *mut V8InspectorImpl,
        context_group_id: i32,
        session_id: i32,
        channel: *mut ManagedChannel,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
        embedder_state: *mut V8EmbedderState,
    ) -> *mut Self {
        let _debugger_barrier = rt::guard(&raw mut debugger_barrier);
        {
            rt::temp!(t, V8EmbedderState);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(
                p,
                inspector,
                context_group_id,
                session_id,
                channel,
                state,
                client_trust_level,
                <shared_ptr<V8DebuggerBarrier>>::new_move(&raw mut debugger_barrier),
                {
                    *t.p() = V8EmbedderState::new_move(embedder_state);
                    t.live()
                },
            );
            p
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        context_group_id: i32,
        session_id: i32,
        channel: *mut ManagedChannel,
        saved_state: StringView,
        client_trust_level: ClientTrustLevel,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
        embedder_state: *mut V8EmbedderState,
    ) {
        let _debugger_barrier = rt::guard(&raw mut debugger_barrier);
        *(this as *mut V8InspectorSession) = V8InspectorSession::new();
        *rt::base_after::<V8InspectorSession, _, FrontendChannel>(this) = FrontendChannel::new();
        (*this).base_v8_inspector_session.vptr = rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE);
        (*this).base_frontend_channel.vptr = rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE, 1);
        (*this).m_context_group_id = context_group_id;
        (*this).m_session_id = session_id;
        (*this).m_inspector = inspector;
        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::construct_managed_channel(
            &raw mut (*this).m_channel,
            channel,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_108_VALUE.p() }),
        );
        (*this).m_custom_object_formatter_enabled = false;
        UberDispatcher::construct(&raw mut (*this).m_dispatcher, rt::base_after::<V8InspectorSession, _, _>(this));
        (*this).m_state = parse_state(saved_state);
        (*this).m_runtime_agent = unique_ptr::<V8RuntimeAgentImpl, default_delete<V8RuntimeAgentImpl>>::from_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).m_debugger_agent =
            unique_ptr::<V8DebuggerAgentImpl, default_delete<V8DebuggerAgentImpl>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        (*this).m_heap_profiler_agent =
            unique_ptr::<V8HeapProfilerAgentImpl, default_delete<V8HeapProfilerAgentImpl>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        (*this).m_profiler_agent =
            unique_ptr::<V8ProfilerAgentImpl, default_delete<V8ProfilerAgentImpl>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            );
        (*this).m_console_agent = unique_ptr::<V8ConsoleAgentImpl, default_delete<V8ConsoleAgentImpl>>::from_mutrtcvoid(
            std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).m_schema_agent =
            unique_ptr::<V8SchemaAgentImpl, default_delete<V8SchemaAgentImpl>>::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        (*this).m_inspected_objects = VectorV8InspectorSessionInspectable::new();
        (*this).use_binary_protocol = false;
        (*this).m_client_trust_level = client_trust_level;
        (*this).m_weak_this = weak_ptr::<Self>::new();
        {
            rt::temp!(t, String16);
            DictionaryValue::get_boolean(
                (*this).m_state.arrow(),
                {
                    String16::construct_from_str(t.p(), c"use_binary_protocol".as_ptr());
                    t.live()
                },
                &raw mut (*this).use_binary_protocol,
            );
        }
        {
            rt::temp!(t, String16);
            let p = rt::operator_new(size_of::<V8RuntimeAgentImpl>()) as *mut V8RuntimeAgentImpl;
            V8RuntimeAgentImpl::construct(
                p,
                this,
                rt::base_after::<V8InspectorSession, _, _>(this),
                Self::agent_state(this, {
                    String16::construct_from_str(t.p(), DOMAIN_NAME.p() as *const i8);
                    t.live()
                }),
                <shared_ptr<V8DebuggerBarrier>>::new_move(&raw mut debugger_barrier),
            );
            unique_ptr::<V8RuntimeAgentImpl, default_delete<V8RuntimeAgentImpl>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).m_runtime_agent,
                p,
            );
        }
        Dispatcher::wire(&raw mut (*this).m_dispatcher, (*this).m_runtime_agent.get() as *mut Backend);
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>);
            let p = rt::operator_new(size_of::<V8DebuggerAgentImpl>()) as *mut V8DebuggerAgentImpl;
            V8DebuggerAgentImpl::construct(
                p,
                this,
                rt::base_after::<V8InspectorSession, _, _>(this),
                Self::agent_state(this, {
                    String16::construct_from_str(t.p(), Debugger::DOMAIN_NAME.p() as *const i8);
                    t.live()
                }),
                {
                    *t_2.p() = vector::<V8URLBreakpoint, allocator<V8URLBreakpoint>>::new_move(
                        &raw mut (*embedder_state).url_breakpoints,
                    );
                    t_2.live()
                },
            );
            unique_ptr::<V8DebuggerAgentImpl, default_delete<V8DebuggerAgentImpl>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).m_debugger_agent,
                p,
            );
        }
        Debugger::Dispatcher::wire(
            &raw mut (*this).m_dispatcher,
            (*this).m_debugger_agent.get() as *mut Debugger::Backend,
        );
        {
            rt::temp!(t, String16);
            let p = rt::operator_new(size_of::<V8ConsoleAgentImpl>()) as *mut V8ConsoleAgentImpl;
            V8ConsoleAgentImpl::construct(
                p,
                this,
                rt::base_after::<V8InspectorSession, _, _>(this),
                Self::agent_state(this, {
                    String16::construct_from_str(t.p(), Console::DOMAIN_NAME.p() as *const i8);
                    t.live()
                }),
            );
            unique_ptr::<V8ConsoleAgentImpl, default_delete<V8ConsoleAgentImpl>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).m_console_agent,
                p,
            );
        }
        Console::Dispatcher::wire(
            &raw mut (*this).m_dispatcher,
            (*this).m_console_agent.get() as *mut Console::Backend,
        );
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            {
                rt::temp!(t, String16);
                let p = rt::operator_new(size_of::<V8ProfilerAgentImpl>()) as *mut V8ProfilerAgentImpl;
                V8ProfilerAgentImpl::construct(
                    p,
                    this,
                    rt::base_after::<V8InspectorSession, _, _>(this),
                    Self::agent_state(this, {
                        String16::construct_from_str(t.p(), Profiler::DOMAIN_NAME.p() as *const i8);
                        t.live()
                    }),
                );
                unique_ptr::<V8ProfilerAgentImpl, default_delete<V8ProfilerAgentImpl>>::reset_ptr::<(), (), ()>(
                    &raw mut (*this).m_profiler_agent,
                    p,
                );
            }
            Profiler::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_profiler_agent.get() as *mut Profiler::Backend,
            );
            {
                rt::temp!(t, String16);
                let p = rt::operator_new(size_of::<V8HeapProfilerAgentImpl>()) as *mut V8HeapProfilerAgentImpl;
                V8HeapProfilerAgentImpl::construct(
                    p,
                    this,
                    rt::base_after::<V8InspectorSession, _, _>(this),
                    Self::agent_state(this, {
                        String16::construct_from_str(t.p(), HeapProfiler::DOMAIN_NAME.p() as *const i8);
                        t.live()
                    }),
                );
                unique_ptr::<V8HeapProfilerAgentImpl, default_delete<V8HeapProfilerAgentImpl>>::reset_ptr::<(), (), ()>(
                    &raw mut (*this).m_heap_profiler_agent,
                    p,
                );
            }
            HeapProfiler::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_heap_profiler_agent.get() as *mut HeapProfiler::Backend,
            );
            {
                rt::temp!(t, String16);
                let p = rt::operator_new(size_of::<V8SchemaAgentImpl>()) as *mut V8SchemaAgentImpl;
                V8SchemaAgentImpl::construct(
                    p,
                    this,
                    rt::base_after::<V8InspectorSession, _, _>(this),
                    Self::agent_state(this, {
                        String16::construct_from_str(t.p(), Schema::DOMAIN_NAME.p() as *const i8);
                        t.live()
                    }),
                );
                unique_ptr::<V8SchemaAgentImpl, default_delete<V8SchemaAgentImpl>>::reset_ptr::<(), (), ()>(
                    &raw mut (*this).m_schema_agent,
                    p,
                );
            }
            Schema::Dispatcher::wire(
                &raw mut (*this).m_dispatcher,
                (*this).m_schema_agent.get() as *mut Schema::Backend,
            );
        }
    }

    pub unsafe fn restore(this: *mut Self, saved_state: StringView) {
        if StringView::length(&raw const saved_state) != 0 {
            V8RuntimeAgentImpl::restore((*this).m_runtime_agent.arrow());
            V8DebuggerAgentImpl::restore((*this).m_debugger_agent.arrow());
            if (*this).m_heap_profiler_agent.to_bool() {
                V8HeapProfilerAgentImpl::restore((*this).m_heap_profiler_agent.arrow());
            }
            if (*this).m_profiler_agent.to_bool() {
                V8ProfilerAgentImpl::restore((*this).m_profiler_agent.arrow());
            }
            V8ConsoleAgentImpl::restore((*this).m_console_agent.arrow());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_v8_inspector_session.vptr = rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE);
        (*this).base_frontend_channel.vptr = rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE, 1);
        {
            let _scope = rt::scoped(IsolateScope::new(V8InspectorImpl::isolate((*this).m_inspector)));
            Self::discard_injected_scripts(this);
            {
                rt::temp!(t, DispatchResponse);
                V8ConsoleAgentImpl::disable(t.p(), (*this).m_console_agent.arrow());
                t.live();
            }
            if (*this).m_profiler_agent.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    V8ProfilerAgentImpl::disable(t.p(), (*this).m_profiler_agent.arrow());
                    t.live();
                }
            }
            if (*this).m_heap_profiler_agent.to_bool() {
                {
                    rt::temp!(t, DispatchResponse);
                    V8HeapProfilerAgentImpl::disable(t.p(), (*this).m_heap_profiler_agent.arrow());
                    t.live();
                }
            }
            {
                rt::temp!(t, DispatchResponse);
                V8DebuggerAgentImpl::disable(t.p(), (*this).m_debugger_agent.arrow());
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                V8RuntimeAgentImpl::disable(t.p(), (*this).m_runtime_agent.arrow());
                t.live();
            }
            V8InspectorImpl::disconnect((*this).m_inspector, this);
        }
        weak_ptr::<Self>::destroy(&raw mut (*this).m_weak_this);
        VectorV8InspectorSessionInspectable::destroy_2(&raw mut (*this).m_inspected_objects);
        unique_ptr::<V8SchemaAgentImpl, default_delete<V8SchemaAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_schema_agent,
        );
        unique_ptr::<V8ConsoleAgentImpl, default_delete<V8ConsoleAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_console_agent,
        );
        unique_ptr::<V8ProfilerAgentImpl, default_delete<V8ProfilerAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_profiler_agent,
        );
        unique_ptr::<V8HeapProfilerAgentImpl, default_delete<V8HeapProfilerAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_heap_profiler_agent,
        );
        unique_ptr::<V8DebuggerAgentImpl, default_delete<V8DebuggerAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_debugger_agent,
        );
        unique_ptr::<V8RuntimeAgentImpl, default_delete<V8RuntimeAgentImpl>>::destroy::<(), (), ()>(
            &raw mut (*this).m_runtime_agent,
        );
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::destroy::<(), (), ()>(&raw mut (*this).m_state);
        UberDispatcher::destroy(&raw mut (*this).m_dispatcher);
        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::destroy(&raw mut (*this).m_channel);
        FrontendChannel::destroy(rt::base_after::<V8InspectorSession, _, _>(this));
        V8InspectorSession::destroy(this as *mut V8InspectorSession);
    }

    pub unsafe fn agent_state(this: *mut Self, name: *const String16) -> *mut DictionaryValue {
        let mut state = DictionaryValue::get_object((*this).m_state.arrow(), name);
        if state.is_null() {
            rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, new_state = DictionaryValue::create());
            state = new_state.get();
            DictionaryValue::set_object(
                (*this).m_state.arrow(),
                name,
                unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new_move(&raw mut new_state),
            );
        }
        state
    }

    pub unsafe fn serialize_for_frontend(
        this: *mut Self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        let _message = rt::guard(&raw mut message);
        rt::object!(vector<u8, allocator<u8>>, cbor = Serializable::serialize(message.arrow()));
        if (*this).use_binary_protocol {
            return string_buffer_from_u8(&mut rt::scoped(vector::<u8, allocator<u8>>::new_move(cbor)).0);
        }
        rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
        check!(
            convert_cbor_to_json(span_from_vector::<u8>(cbor), &raw mut json).ok(),
            c"ConvertCBORToJSON(SpanFrom(cbor), &json).ok()"
        );
        string_buffer_from_u8(&mut rt::scoped(vector::<u8, allocator<u8>>::new_move(&raw mut json)).0)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// protocol::FrontendChannel implementation.
    pub unsafe fn send_protocol_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(&raw mut message);
        ManagedChannel::send_response(
            BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel),
            call_id,
            Self::serialize_for_frontend(
                this,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut message),
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn send_protocol_notification(
        this: *mut Self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(&raw mut message);
        ManagedChannel::send_notification(
            BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel),
            Self::serialize_for_frontend(
                this,
                unique_ptr::<Serializable, default_delete<Serializable>>::new_move(&raw mut message),
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {
        ManagedChannel::flush_protocol_notifications(BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(
            &raw const (*this).m_channel,
        ));
    }

    pub unsafe fn reset(this: *mut Self) {
        V8DebuggerAgentImpl::reset((*this).m_debugger_agent.arrow());
        V8RuntimeAgentImpl::reset((*this).m_runtime_agent.arrow());
        Self::discard_injected_scripts(this);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_injected_scripts(this: *mut Self) {
        VectorV8InspectorSessionInspectable::clear_2(&raw mut (*this).m_inspected_objects);
        let mut session_id = (*this).m_session_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<DiscardInjectedScriptsClosure>(
                    t.p(),
                    DiscardInjectedScriptsClosure { session_id: &raw mut session_id },
                );
                t.live()
            });
        }
        PromiseHandlerTracker::make_weak_for_session(
            V8InspectorImpl::promise_handler_tracker((*this).m_inspector),
            session_id,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardInjectedScriptsClosure {
    pub session_id: *mut i32,
}

impl DiscardInjectedScriptsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        InspectedContext::discard_injected_script(context, *(*this).session_id);
    }
}

rt::forward!(DiscardInjectedScriptsClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8InspectorSessionImpl {
    pub unsafe fn find_injected_script(
        ret: *mut DispatchResponse,
        this: *mut Self,
        context_id: i32,
        injected_script: *mut shared_ptr<InjectedScript>,
        inspected_context: *mut shared_ptr<InspectedContext>,
    ) {
        <shared_ptr<InjectedScript>>::assign_move(
            injected_script,
            &mut rt::scoped(<shared_ptr<InjectedScript>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
        );
        rt::scoped!(
            shared_ptr<InspectedContext>,
            context = V8InspectorImpl::get_context_with_context_id(
                (*this).m_inspector,
                (*this).m_context_group_id,
                context_id
            )
        );
        if !context.to_bool() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Cannot find context with specified id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        <shared_ptr<InjectedScript>>::assign_move(
            injected_script,
            &mut rt::scoped(InspectedContext::get_injected_script(context.arrow(), (*this).m_session_id)).0,
        );
        if !(*injected_script).to_bool() {
            <shared_ptr<InjectedScript>>::assign_move(
                injected_script,
                &mut rt::scoped(InspectedContext::create_injected_script(context.arrow(), (*this).m_session_id)).0,
            );
            if (*this).m_custom_object_formatter_enabled {
                InjectedScript::set_custom_object_formatter_enabled((*injected_script).arrow(), true);
            }
        }
        if !inspected_context.is_null() {
            <shared_ptr<InspectedContext>>::assign(inspected_context, context);
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn isolate_id(this: *const Self) -> usize {
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            V8InspectorImpl::isolate_id((*this).m_inspector)
        } else {
            0
        }
    }

    pub unsafe fn find_injected_script_remote_object_id_base(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object_id: *mut RemoteObjectIdBase,
        injected_script: *mut shared_ptr<InjectedScript>,
        inspected_context: *mut shared_ptr<InspectedContext>,
    ) {
        if (*object_id).isolate_id() != Self::isolate_id(this) {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"Cannot find context with specified id".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            return;
        }
        Self::find_injected_script(ret, this, (*object_id).context_id(), injected_script, inspected_context);
    }

    pub unsafe fn release_object_group(this: *mut Self, object_group: StringView) {
        {
            rt::temp!(t, String16);
            to_string16(t.p(), &raw const object_group);
            Self::release_object_group_string16(this, t.live());
        }
    }

    pub unsafe fn release_object_group_string16(this: *mut Self, object_group: *const String16) {
        let mut session_id = (*this).m_session_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<ReleaseObjectGroupClosure>(
                    t.p(),
                    ReleaseObjectGroupClosure { object_group, session_id: &raw mut session_id },
                );
                t.live()
            });
        }
        if !String16::is_empty(object_group) {
            PromiseHandlerTracker::make_weak_for_object_group(
                V8InspectorImpl::promise_handler_tracker((*this).m_inspector),
                (*this).m_session_id,
                object_group,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseObjectGroupClosure {
    pub object_group: *const String16,
    pub session_id: *mut i32,
}

impl ReleaseObjectGroupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        rt::scoped!(
            shared_ptr<InjectedScript>,
            injected_script = InspectedContext::get_injected_script(context, *(*this).session_id)
        );
        if injected_script.to_bool() {
            InjectedScript::release_object_group(injected_script.arrow(), (*this).object_group);
        }
    }
}

rt::forward!(ReleaseObjectGroupClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8InspectorSessionImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn unwrap_object_string_buffer(
        this: *mut Self,
        error: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
        object_id: StringView,
        object: *mut Local<Value>,
        context: *mut Local<Context>,
        object_group: *mut unique_ptr<StringBuffer, default_delete<StringBuffer>>,
    ) -> bool {
        rt::scoped!(String16, object_group_string = String16::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, String16);
            to_string16(t.p(), &raw const object_id);
            Self::unwrap_object(
                response,
                this,
                t.live(),
                object,
                context,
                if !object_group.is_null() { &raw mut object_group_string } else { std::ptr::null_mut::<String16>() },
            );
        }
        let _response = rt::guard(response);
        if DispatchResponse::is_error(response) {
            if !error.is_null() {
                let msg = DispatchResponse::message(response);
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, unique_ptr<StringBuffer, default_delete<StringBuffer>>);
                    String16::from_utf8(t.p(), string::data(msg), string::size(msg));
                    *t_2.p() = string_buffer_from(t.live());
                    unique_ptr::<StringBuffer, default_delete<StringBuffer>>::assign_move::<(), (), ()>(
                        error,
                        t_2.live(),
                    );
                }
            }
            return false;
        }
        if !object_group.is_null() {
            unique_ptr::<StringBuffer, default_delete<StringBuffer>>::assign_move::<(), (), ()>(
                object_group,
                &mut rt::scoped(string_buffer_from(
                    &mut rt::scoped(String16::new_move(&raw mut object_group_string)).0,
                ))
                .0,
            );
        }
        true
    }

    pub unsafe fn unwrap_object(
        ret: *mut DispatchResponse,
        this: *mut Self,
        object_id: *const String16,
        object: *mut Local<Value>,
        context: *mut Local<Context>,
        object_group: *mut String16,
    ) {
        rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
        rt::object!(DispatchResponse, response = RemoteObjectId::parse(object_id, &raw mut remote_id));
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::temp!(t, DispatchResponse);
            Self::find_injected_script_remote_object_id_base(
                t.p(),
                this,
                remote_id.get() as *mut RemoteObjectIdBase,
                &raw mut injected_script,
                &raw mut inspected_context,
            );
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        {
            rt::temp!(t, DispatchResponse);
            InjectedScript::find_object(t.p(), injected_script.arrow(), remote_id.deref(), object);
            DispatchResponse::assign_move(response, t.live());
        }
        if !DispatchResponse::is_success(response) {
            *ret = DispatchResponse::new_move(response);
            return;
        }
        *context = InspectedContext::context(InjectedScript::context(injected_script.arrow()));
        if !object_group.is_null() {
            {
                rt::temp!(t, String16);
                InjectedScript::object_group_name(t.p(), injected_script.arrow(), remote_id.deref());
                String16::assign_move(object_group, t.live());
            }
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_object(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        group_name: StringView,
        generate_preview: bool,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        rt::temp!(t, String16);
        rt::temp!(t_2, unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>);
        to_string16(t.p(), &raw const group_name);
        *t_2.p() = Self::wrap_object_string16(this, context, value, t.live(), generate_preview);
        unique_ptr::from_unique_ptr_2::<Runtime::RemoteObject, ProtocolObject<Runtime::RemoteObject>>(t_2.live())
    }

    pub unsafe fn wrap_object_string16(
        this: *mut Self,
        context: Local<Context>,
        value: Local<Value>,
        group_name: *const String16,
        generate_preview: bool,
    ) -> unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>> {
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::temp!(t, DispatchResponse);
            Self::find_injected_script(
                t.p(),
                this,
                InspectedContext::context_id_with_context(context),
                &raw mut injected_script,
                &raw mut inspected_context,
            );
            t.live();
        }
        if !injected_script.to_bool() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>, result = unique_ptr::<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            InjectedScript::wrap_object(
                response,
                injected_script.arrow(),
                value,
                group_name,
                {
                    if generate_preview {
                        WrapOptions::construct_move(t_2.p(), {
                            *t.p() = WrapOptions {
                                mode: WrapMode::Preview,
                                serialization_options: WrapSerializationOptions {
                                    max_depth: MAX_INT,
                                    additional_parameters: Global::<Object>::new(),
                                },
                            };
                            t.live()
                        });
                    } else {
                        WrapOptions::construct_move(t_2.p(), {
                            *t_3.p() = WrapOptions {
                                mode: WrapMode::IdOnly,
                                serialization_options: WrapSerializationOptions {
                                    max_depth: MAX_INT,
                                    additional_parameters: Global::<Object>::new(),
                                },
                            };
                            t_3.live()
                        });
                    }
                    t_2.live()
                },
                &raw mut result,
            );
        }
        let _response = rt::guard(response);
        // Wrapping can fail after the remote object was partially built, e.g. when a
        // custom formatter terminated execution. Don't return the partial result in
        // that case, so that callers don't continue to call into V8.
        if !DispatchResponse::is_success(response) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::new_move(&raw mut result)
    }

    pub unsafe fn wrap_table(
        this: *mut Self,
        context: Local<Context>,
        table: Local<Object>,
        columns: MaybeLocal<Array>,
    ) -> unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>> {
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::temp!(t, DispatchResponse);
            Self::find_injected_script(
                t.p(),
                this,
                InspectedContext::context_id_with_context(context),
                &raw mut injected_script,
                &raw mut inspected_context,
            );
            t.live();
        }
        if !injected_script.to_bool() {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        InjectedScript::wrap_table(injected_script.arrow(), table, columns)
    }

    pub unsafe fn set_custom_object_formatter_enabled(this: *mut Self, mut enabled: bool) {
        (*this).m_custom_object_formatter_enabled = enabled;
        let mut session_id = (*this).m_session_id;
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<
                    SetCustomObjectFormatterEnabledClosure,
                >(
                    t.p(),
                    SetCustomObjectFormatterEnabledClosure {
                        enabled: &raw mut enabled,
                        session_id: &raw mut session_id,
                    },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetCustomObjectFormatterEnabledClosure {
    pub enabled: *mut bool,
    pub session_id: *mut i32,
}

impl SetCustomObjectFormatterEnabledClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        rt::scoped!(
            shared_ptr<InjectedScript>,
            injected_script = InspectedContext::get_injected_script(context, *(*this).session_id)
        );
        if injected_script.to_bool() {
            InjectedScript::set_custom_object_formatter_enabled(injected_script.arrow(), *(*this).enabled);
        }
    }
}

rt::forward!(SetCustomObjectFormatterEnabledClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8InspectorSessionImpl {
    pub unsafe fn report_all_contexts(this: *mut Self, mut agent: *mut V8RuntimeAgentImpl) {
        {
            rt::temp!(t, function<*const __policy_storage, *mut InspectedContext>);
            V8InspectorImpl::for_each_context((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut InspectedContext>::construct::<ReportAllContextsClosure>(
                    t.p(),
                    ReportAllContextsClosure { agent: &raw mut agent },
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportAllContextsClosure {
    pub agent: *mut *mut V8RuntimeAgentImpl,
}

impl ReportAllContextsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, context: *mut InspectedContext) {
        V8RuntimeAgentImpl::report_execution_context_created(*(*this).agent, context);
    }
}

rt::forward!(ReportAllContextsClosure as CallWithArgs<*mut InspectedContext, ()>: call(this: *const Self, context: *mut InspectedContext) = Self::call);

impl V8InspectorSessionImpl {
    #[cfg(not(feature = "libv8.so"))]
    /// V8InspectorSession implementation.
    pub unsafe fn dispatch_protocol_message(this: *mut Self, message: StringView, associated_data: StringView) {
        rt::object!(
            allow_script = AllowJavascriptExecutionScope::construct(V8InspectorImpl::isolate((*this).m_inspector))
        );
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(this));
        rt::scoped!(vector<u8, allocator<u8>>, converted_cbor = vector::<u8, allocator<u8>>::new());
        let cbor: span<u8, *const u8> = if is_cbor_message(message) {
            (*this).use_binary_protocol = true;
            {
                rt::temp!(t, String16);
                DictionaryValue::set_boolean(
                    (*this).m_state.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"use_binary_protocol".as_ptr());
                        t.live()
                    },
                    true,
                );
            }
            span::<u8, *const u8>::with_first(
                StringView::characters8(&raw const message),
                StringView::length(&raw const message),
            )
        } else {
            // We're ignoring the return value of the conversion function
            // intentionally. It means the |parsed_message| below will be nullptr.
            let status = convert_to_cbor(message, &raw mut converted_cbor);
            if !status.ok() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, DispatchResponse);
                    ManagedChannel::send_notification(
                        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel),
                        Self::serialize_for_frontend(
                            this,
                            create_error_notification({
                                DispatchResponse::parse_error(t_2.p(), {
                                    Status::to_ascii_string(t.p(), &raw const status);
                                    t.live()
                                });
                                t_2.live()
                            }),
                        ),
                    );
                }
                return;
            }
            span_from_vector::<u8>(&raw const converted_cbor)
        };
        rt::scoped!(string, associated_data_copy = string::new());
        let associated_data_view: string_view = if StringView::is8_bit(&raw const associated_data) {
            string_view::with_s(
                StringView::characters8(&raw const associated_data) as *const i8,
                StringView::length(&raw const associated_data),
            )
        } else {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, string);
                String16::utf8(t_2.p(), {
                    to_string16(t.p(), &raw const associated_data);
                    t.live()
                });
                string::assign_move(&raw mut associated_data_copy, t_2.live());
            }
            string::to_string_view(&raw const associated_data_copy)
        };
        rt::object!(
            dispatchable = Dispatchable::construct(cbor, associated_data_view, &mut rt::scoped(function_28::new()).0)
        );
        if !Dispatchable::ok(dispatchable) {
            if !Dispatchable::has_call_id(dispatchable) {
                {
                    rt::temp!(t, DispatchResponse);
                    ManagedChannel::send_notification(
                        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel),
                        Self::serialize_for_frontend(
                            this,
                            create_error_notification({
                                Dispatchable::dispatch_error(t.p(), dispatchable);
                                t.live()
                            }),
                        ),
                    );
                }
            } else {
                {
                    rt::temp!(t, DispatchResponse);
                    ManagedChannel::send_response(
                        BasicPersistent::<ManagedChannel, StrongPersistentPolicy>::arrow(&raw const (*this).m_channel),
                        Dispatchable::call_id(dispatchable),
                        Self::serialize_for_frontend(
                            this,
                            create_error_response(Dispatchable::call_id(dispatchable), {
                                Dispatchable::dispatch_error(t.p(), dispatchable);
                                t.live()
                            }),
                        ),
                    );
                }
            }
            return;
        }
        UberDispatcher::dispatch(&raw mut (*this).m_dispatcher, dispatchable);
    }

    pub unsafe fn state(ret: *mut vector<u8, allocator<u8>>, this: *mut Self) {
        Serializable::serialize(ret, (*this).m_state.arrow() as *const Serializable);
    }

    pub unsafe fn supported_domains(ret: *mut VectorDomain, this: *mut Self) {
        rt::object!(VectorDomain_2, domains = Self::supported_domains_impl(this));
        *ret = VectorDomain::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < VectorDomain_2::size(domains) {
            VectorDomain::push_back(
                ret,
                &mut rt::scoped(unique_ptr::<Domain, default_delete<Domain>>::from_unique_ptr_2::<
                    Schema::Domain,
                    ProtocolObject<Schema::Domain>,
                >(VectorDomain_2::index_mut(domains, i)))
                .0,
            );
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn supported_domains_impl(ret: *mut VectorDomain_2, this: *mut Self) {
        *ret = VectorDomain_2::new();
        let _result = rt::guard(ret);
        {
            rt::temp!(t, DomainBuilder<0>);
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_4, unique_ptr<Schema::Domain, default_delete<Schema::Domain>>);
            *t.p() = Schema::Domain::create();
            *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                DomainBuilder::<0>::set_name(t.live(), {
                    String16::construct_from_str(t_3.p(), DOMAIN_NAME.p() as *const i8);
                    t_3.live()
                }),
                {
                    String16::construct_from_str(t_2.p(), METAINFO_VERSION.p() as *const i8);
                    t_2.live()
                },
            ));
            VectorDomain_2::push_back(ret, t_4.live());
        }
        {
            rt::temp!(t, DomainBuilder<0>);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, unique_ptr<Schema::Domain, default_delete<Schema::Domain>>);
            *t.p() = Schema::Domain::create();
            *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                DomainBuilder::<0>::set_name(t.live(), {
                    String16::construct_from_str(t_2.p(), Debugger::DOMAIN_NAME.p() as *const i8);
                    t_2.live()
                }),
                {
                    String16::construct_from_str(t_3.p(), Debugger::METAINFO_VERSION.p() as *const i8);
                    t_3.live()
                },
            ));
            VectorDomain_2::push_back(ret, t_4.live());
        }
        if matches!((*this).m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            {
                rt::temp!(t, DomainBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, unique_ptr<Schema::Domain, default_delete<Schema::Domain>>);
                *t.p() = Schema::Domain::create();
                *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                    DomainBuilder::<0>::set_name(t.live(), {
                        String16::construct_from_str(t_2.p(), Profiler::DOMAIN_NAME.p() as *const i8);
                        t_2.live()
                    }),
                    {
                        String16::construct_from_str(t_3.p(), Profiler::METAINFO_VERSION.p() as *const i8);
                        t_3.live()
                    },
                ));
                VectorDomain_2::push_back(ret, t_4.live());
            }
            {
                rt::temp!(t, DomainBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, unique_ptr<Schema::Domain, default_delete<Schema::Domain>>);
                *t.p() = Schema::Domain::create();
                *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                    DomainBuilder::<0>::set_name(t.live(), {
                        String16::construct_from_str(t_2.p(), HeapProfiler::DOMAIN_NAME.p() as *const i8);
                        t_2.live()
                    }),
                    {
                        String16::construct_from_str(t_3.p(), HeapProfiler::METAINFO_VERSION.p() as *const i8);
                        t_3.live()
                    },
                ));
                VectorDomain_2::push_back(ret, t_4.live());
            }
            {
                rt::temp!(t, DomainBuilder<0>);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, unique_ptr<Schema::Domain, default_delete<Schema::Domain>>);
                *t.p() = Schema::Domain::create();
                *t_4.p() = DomainBuilder::<6>::build(DomainBuilder::<2>::set_version(
                    DomainBuilder::<0>::set_name(t.live(), {
                        String16::construct_from_str(t_2.p(), Schema::DOMAIN_NAME.p() as *const i8);
                        t_2.live()
                    }),
                    {
                        String16::construct_from_str(t_3.p(), Schema::METAINFO_VERSION.p() as *const i8);
                        t_3.live()
                    },
                ));
                VectorDomain_2::push_back(ret, t_4.live());
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn add_inspected_object(
        this: *mut Self,
        mut inspectable: unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        let _inspectable = rt::guard(&raw mut inspectable);
        VectorV8InspectorSessionInspectable::insert_wrap_iter_4(
            &raw mut (*this).m_inspected_objects,
            __wrap_iter::<
                *const unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
            >::from_ptr(VectorV8InspectorSessionInspectable::begin_mut(
                &raw mut (*this).m_inspected_objects,
            )),
            &raw mut inspectable,
        );
        if VectorV8InspectorSessionInspectable::size(&raw const (*this).m_inspected_objects)
            > Self::INSPECTED_OBJECT_BUFFER_SIZE as usize
        {
            VectorV8InspectorSessionInspectable::resize_usize_2(
                &raw mut (*this).m_inspected_objects,
                Self::INSPECTED_OBJECT_BUFFER_SIZE as usize,
            );
        }
    }

    pub unsafe fn inspected_object(this: *mut Self, num: u32) -> *mut V8InspectorSessionInspectable {
        if num as usize >= VectorV8InspectorSessionInspectable::size(&raw const (*this).m_inspected_objects) {
            return std::ptr::null_mut::<V8InspectorSessionInspectable>();
        }
        (*VectorV8InspectorSessionInspectable::index_mut(&raw mut (*this).m_inspected_objects, num as usize)).get()
    }

    pub unsafe fn schedule_pause_on_next_statement(
        this: *mut Self,
        break_reason: StringView,
        break_details: StringView,
    ) {
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        convert_to_cbor(break_details, &raw mut cbor);
        {
            rt::temp!(t, String16);
            V8DebuggerAgentImpl::schedule_pause_on_next_statement(
                (*this).m_debugger_agent.arrow(),
                {
                    to_string16(t.p(), &raw const break_reason);
                    t.live()
                },
                DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    vector::<u8, allocator<u8>>::data_mut(&raw mut cbor),
                    vector::<u8, allocator<u8>>::size(&raw const cbor),
                )),
            );
        }
    }

    pub unsafe fn cancel_pause_on_next_statement(this: *mut Self) {
        V8DebuggerAgentImpl::cancel_pause_on_next_statement((*this).m_debugger_agent.arrow());
    }

    pub unsafe fn break_program(this: *mut Self, break_reason: StringView, break_details: StringView) {
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        convert_to_cbor(break_details, &raw mut cbor);
        {
            rt::temp!(t, String16);
            V8DebuggerAgentImpl::break_program(
                (*this).m_debugger_agent.arrow(),
                {
                    to_string16(t.p(), &raw const break_reason);
                    t.live()
                },
                DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(
                    vector::<u8, allocator<u8>>::data_mut(&raw mut cbor),
                    vector::<u8, allocator<u8>>::size(&raw const cbor),
                )),
            );
        }
    }

    pub unsafe fn set_skip_all_pauses(this: *mut Self, skip: bool) {
        {
            rt::temp!(t, DispatchResponse);
            V8DebuggerAgentImpl::set_skip_all_pauses(t.p(), (*this).m_debugger_agent.arrow(), skip);
            t.live();
        }
    }

    pub unsafe fn set_skip_all_pauses_for_internal_use(this: *mut Self, skip: bool) {
        V8DebuggerAgentImpl::set_skip_all_pauses_for_internal_use((*this).m_debugger_agent.arrow(), skip);
    }

    pub unsafe fn resume(this: *mut Self, terminate_on_resume: bool) {
        {
            rt::temp!(t, DispatchResponse);
            V8DebuggerAgentImpl::resume(
                t.p(),
                (*this).m_debugger_agent.arrow(),
                optional::<bool>::from_v_ref(terminate_on_resume),
            );
            t.live();
        }
    }

    pub unsafe fn step_over(this: *mut Self) {
        {
            rt::temp!(t, DispatchResponse);
            V8DebuggerAgentImpl::step_over(
                t.p(),
                (*this).m_debugger_agent.arrow(),
                unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new(),
                unique_ptr::<VectorLocationRange, default_delete<VectorLocationRange>>::new(),
            );
            t.live();
        }
    }

    pub unsafe fn search_in_text_by_lines(
        ret: *mut VectorSearchMatch,
        this: *mut Self,
        text: StringView,
        query: StringView,
        case_sensitive: bool,
        is_regex: bool,
    ) {
        // TODO(dgozman): search may operate on StringView and avoid copying |text|.
        rt::local!(matches, VectorSearchMatch_2);
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            search_in_text_by_lines_impl(
                matches,
                (*this).m_inspector,
                {
                    to_string16(t.p(), &raw const text);
                    t.live()
                },
                {
                    to_string16(t_2.p(), &raw const query);
                    t_2.live()
                },
                case_sensitive,
                is_regex,
            );
        }
        let _matches = rt::guard(matches);
        *ret = VectorSearchMatch::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < VectorSearchMatch_2::size(matches) {
            VectorSearchMatch::push_back(
                ret,
                &mut rt::scoped(unique_ptr::<SearchMatch, default_delete<SearchMatch>>::from_unique_ptr_search_match(
                    VectorSearchMatch_2::index_mut(matches, i),
                ))
                .0,
            );
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn trigger_precise_coverage_delta_update(this: *mut Self, occasion: StringView) {
        if (*this).m_profiler_agent.to_bool() {
            {
                rt::temp!(t, String16);
                V8ProfilerAgentImpl::trigger_precise_coverage_delta_update((*this).m_profiler_agent.arrow(), {
                    to_string16(t.p(), &raw const occasion);
                    t.live()
                });
            }
        }
    }

    pub unsafe fn evaluate(
        this: *mut Self,
        context: Local<Context>,
        expression: StringView,
        include_command_line_api: bool,
    ) -> EvaluateResult {
        rt::object!(handle_scope = EscapableHandleScope::construct(V8InspectorImpl::isolate((*this).m_inspector)));
        rt::object!(
            scope = InjectedScriptContextScope::construct(this, InspectedContext::context_id_with_context(context))
        );
        if {
            rt::temp!(t, DispatchResponse);
            InjectedScriptScope::initialize(t.p(), scope as *mut InjectedScriptScope);
            !DispatchResponse::is_success(t.live())
        } {
            return EvaluateResult { type_: EvaluateResultResultType::NotRun, value: Local::<Value>::new() };
        }
        // Temporarily allow eval.
        InjectedScriptScope::allow_code_generation_from_strings(scope as *mut InjectedScriptScope);
        InjectedScriptScope::set_try_catch_verbose(scope as *mut InjectedScriptScope);
        if include_command_line_api {
            InjectedScriptScope::install_command_line_api(scope as *mut InjectedScriptScope);
        }
        let maybe_result_value: MaybeLocal<Value> = {
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(
                    InjectedScriptScope::context(scope as *const InjectedScriptScope),
                    MicrotasksScopeType::RunMicrotasks
                )
            );
            let source = to_v8_string_string_view(V8InspectorImpl::isolate((*this).m_inspector), &raw const expression);
            evaluate_global(
                V8InspectorImpl::isolate((*this).m_inspector),
                source,
                EvaluateGlobalMode::Default,
                /* repl_mode= */ false,
            )
        };
        if TryCatch::has_caught(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)) {
            return EvaluateResult {
                type_: EvaluateResultResultType::Exception,
                value: EscapableHandleScope::escape::<Value>(
                    handle_scope,
                    TryCatch::exception(InjectedScriptScope::try_catch(scope as *const InjectedScriptScope)),
                ),
            };
        }
        let mut result = Local::<Value>::new();
        check!(
            MaybeLocal::<Value>::to_local(&raw const maybe_result_value, &raw mut result),
            c"maybeResultValue.ToLocal(&result)"
        );
        EvaluateResult {
            type_: EvaluateResultResultType::Success,
            value: EscapableHandleScope::escape::<Value>(handle_scope, result),
        }
    }

    pub unsafe fn stop(this: *mut Self) { V8DebuggerAgentImpl::stop((*this).m_debugger_agent.arrow()); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_inspector_session_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

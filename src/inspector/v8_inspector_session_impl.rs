// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-inspector-session-impl.cc, src/inspector/v8-inspector-session-impl.h

use std::ptr;
use crate::gen_::include::inspector::Debugger::SearchMatch;
use crate::gen_::include::inspector::Runtime::RemoteObject;
use crate::gen_::include::inspector::Schema::Domain;
use crate::gen_::src::inspector::protocol::{Console, Debugger, HeapProfiler, Profiler, Protocol, Runtime, Schema};
use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::{COMMAND_PREFIX, DOMAIN_NAME, Dispatcher, METAINFO_VERSION};
use crate::gen_::src::inspector::protocol::Schema::DomainBuilder;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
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
use crate::lib::optional::optional_2;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_30_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{
    VectorDomain, VectorDomain_2, VectorSearchMatch, VectorSearchMatch_2, VectorV8InspectorSessionInspectable, vector,
};
use crate::src::base::logging::check;
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::{EvaluateGlobalMode, evaluate_global};
use crate::src::inspector::injected_script::{InjectedScript, InjectedScriptContextScope};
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8InspectorSessionImpl {
    pub base_v8_inspector_session: V8InspectorSession,
    pub base_frontend_channel: FrontendChannel,
    pub m_context_group_id: i32,
    pub m_session_id: i32,
    pub m_inspector: Ptr<V8InspectorImpl>,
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

rt::derives!(V8InspectorSessionImpl, base_v8_inspector_session: V8InspectorSession);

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
    pub unsafe fn new(session: Ptr<V8InspectorSessionImpl>) -> Self { Self { m_this: session.m_weak_this.lock() } }
}

impl rt::Destroy for KeepSessionAliveScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeepSessionAliveScope) { KeepSessionAliveScope::destroy(&*this) }
}

impl V8InspectorSessionImpl {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<V8InspectorSessionImplVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn inspector(&self) -> Ptr<V8InspectorImpl> { self.m_inspector }

    #[inline]
    pub unsafe fn console_agent(&self) -> Ptr<V8ConsoleAgentImpl> { self.m_console_agent.get() }

    #[inline]
    pub unsafe fn debugger_agent(&self) -> Ptr<V8DebuggerAgentImpl> { self.m_debugger_agent.get() }

    #[inline]
    pub unsafe fn profiler_agent(&self) -> Ptr<V8ProfilerAgentImpl> { self.m_profiler_agent.get() }

    #[inline]
    pub unsafe fn runtime_agent(&self) -> Ptr<V8RuntimeAgentImpl> { self.m_runtime_agent.get() }

    #[inline]
    pub unsafe fn heap_profiler_agent(&self) -> Ptr<V8HeapProfilerAgentImpl> { self.m_heap_profiler_agent.get() }

    #[inline]
    pub unsafe fn context_group_id(&self) -> i32 { self.m_context_group_id }

    #[inline]
    pub unsafe fn session_id(&self) -> i32 { self.m_session_id }
}

impl KeepSessionAliveScope {
    #[inline]
    pub unsafe fn destroy(&self) { self.m_this.destroy(); }
}

impl V8InspectorSessionImpl {
    pub const INSPECTED_OBJECT_BUFFER_SIZE: u32 = 5;

    #[inline]
    pub unsafe fn client_trust_level(&self) -> ClientTrustLevel { self.m_client_trust_level }

    #[inline]
    pub unsafe fn set_weak_this(&self, mut weak_this: weak_ptr<Self>) {
        let _weak_this = rt::guard(weak_this.p());
        self.m_weak_this.assign_move(weak_this.p());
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
        type_info: ptr::null(),
        slots: V8InspectorSessionImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            add_inspected_object: |p0, p1| unsafe { (*p0).add_inspected_object(rt::same_bytes(p1)) },
            dispatch_protocol_message: |p0, p1, p2| unsafe { (*p0).dispatch_protocol_message(p1, p2) },
            state: |p0, p1| unsafe { (*p1).state(Ptr::new(p0)) },
            supported_domains: |p0, p1| unsafe { (*p1).supported_domains(Ptr::new(p0)) },
            schedule_pause_on_next_statement: |p0, p1, p2| unsafe { (*p0).schedule_pause_on_next_statement(p1, p2) },
            cancel_pause_on_next_statement: |p0| unsafe { (*p0).cancel_pause_on_next_statement() },
            break_program: |p0, p1, p2| unsafe { (*p0).break_program(p1, p2) },
            set_skip_all_pauses: |p0, p1| unsafe { (*p0).set_skip_all_pauses(p1) },
            set_skip_all_pauses_for_internal_use: |p0, p1| unsafe { (*p0).set_skip_all_pauses_for_internal_use(p1) },
            resume: |p0, p1| unsafe { (*p0).resume(p1) },
            step_over: |p0| unsafe { (*p0).step_over() },
            search_in_text_by_lines: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p1).search_in_text_by_lines(Ptr::new(p0), p2, p3, p4, p5)
            },
            wrap_object: |p0, p1, p2, p3, p4| unsafe {
                (*p0).wrap_object(rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
            },
            unwrap_object: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).unwrap_object_string_buffer(Ptr::new(p1), p2, Ptr::new(p3), Ptr::new(p4), Ptr::new(p5))
            },
            release_object_group: |p0, p1| unsafe { (*p0).release_object_group(p1) },
            trigger_precise_coverage_delta_update: |p0, p1| unsafe { (*p0).trigger_precise_coverage_delta_update(p1) },
            evaluate: |p0, p1, p2, p3| unsafe { (*p0).evaluate(rt::same_bytes(p1), p2, p3) },
            stop: |p0| unsafe { (*p0).stop() },
            send_protocol_response: |p0, p1, p2| unsafe { (*p0).send_protocol_response(p1, rt::same_bytes(p2)) },
            send_protocol_notification: |p0, p1| unsafe { (*p0).send_protocol_notification(rt::same_bytes(p1)) },
            flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(V8InspectorSessionImpl, base_frontend_channel) as isize),
        type_info: ptr::null(),
        slots: FrontendChannelVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                        .cast::<rt::c_void>(),
                );
            },
            send_protocol_response: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .send_protocol_response(p1, rt::same_bytes(p2))
            },
            send_protocol_notification: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .send_protocol_notification(rt::same_bytes(p1))
            },
            flush_protocol_notifications: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(V8InspectorSessionImpl, base_frontend_channel))
                    .cast::<V8InspectorSessionImpl>()
                    .flush_protocol_notifications()
            },
        },
    },
));

pub unsafe fn is_cbor_message(msg: StringView) -> bool {
    if !msg.is8_bit() || msg.length() < 3 {
        return false;
    }
    let bytes = msg.characters8();
    *bytes.add(0) == 0xd8 && (*bytes.add(1) == 0x5a || (*bytes.add(1) == 0x18 && *bytes.add(2) == 0x5a))
}

pub unsafe fn convert_to_cbor(state: StringView, cbor: Ptr<vector<u8, allocator<u8>>>) -> Status {
    if state.is8_bit() {
        convert_json_to_cbor(span::with_first(state.characters8(), state.length()), cbor)
    } else {
        convert_json_to_cbor_u16(span::with_first(state.characters16(), state.length()), cbor)
    }
}

pub unsafe fn parse_state(state: StringView) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
    rt::scoped!(vector<u8, allocator<u8>>, converted = vector::<u8, allocator<u8>>::new());
    let mut cbor = span::<u8>::new();
    if is_cbor_message(state) {
        cbor = span::with_first(state.characters8(), state.length());
    } else if convert_to_cbor(state, converted.p()).ok() {
        cbor = span_from_vector(converted.p());
    }
    if !cbor.empty() {
        rt::scoped!(unique_ptr<Protocol::Value, default_delete<Protocol::Value>>, value = Protocol::Value::parse_binary(cbor.data(), cbor.size()));
        let mut dictionary_value = DictionaryValue::cast_unique_ptr(unique_ptr::new_move(value.p()));
        let _dictionary_value = rt::guard(dictionary_value.p());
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
        string_view_starts_with(method.p(), COMMAND_PREFIX.p().cast())
            || string_view_starts_with(method.p(), Debugger::COMMAND_PREFIX.p().cast())
            || string_view_starts_with(method.p(), Profiler::COMMAND_PREFIX.p().cast())
            || string_view_starts_with(method.p(), HeapProfiler::COMMAND_PREFIX.p().cast())
            || string_view_starts_with(method.p(), Console::COMMAND_PREFIX.p().cast())
            || string_view_starts_with(method.p(), Schema::COMMAND_PREFIX.p().cast())
    }
}

impl V8ContextInfo {
    pub unsafe fn execution_context_id(context: Local<Context>) -> i32 {
        InspectedContext::context_id_with_context(context)
    }
}

impl V8InspectorSessionImpl {
    pub unsafe fn create(
        inspector: Ptr<V8InspectorImpl>,
        context_group_id: i32,
        session_id: i32,
        channel: Ptr<ManagedChannel>,
        state: StringView,
        client_trust_level: ClientTrustLevel,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
        embedder_state: Ptr<V8EmbedderState>,
    ) -> Ptr<Self> {
        let _debugger_barrier = rt::guard(debugger_barrier.p());
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        let a = shared_ptr::new_move(debugger_barrier.p());
        rt::scoped!(V8EmbedderState, t = V8EmbedderState::new_move(embedder_state));
        p.construct(inspector, context_group_id, session_id, channel, state, client_trust_level, a, t.p());
        p
    }

    pub unsafe fn construct(
        &self,
        inspector: Ptr<V8InspectorImpl>,
        context_group_id: i32,
        session_id: i32,
        channel: Ptr<ManagedChannel>,
        saved_state: StringView,
        client_trust_level: ClientTrustLevel,
        mut debugger_barrier: shared_ptr<V8DebuggerBarrier>,
        embedder_state: Ptr<V8EmbedderState>,
    ) {
        let _debugger_barrier = rt::guard(debugger_barrier.p());
        *self.p().cast::<V8InspectorSession>().m() = V8InspectorSession::new();
        *rt::base_after!(self.p(), V8InspectorSession, FrontendChannel).m() = FrontendChannel::new();
        self.m().vptr = Ptr::new(rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE));
        self.m().base_frontend_channel.vptr = Ptr::new(rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE, 1));
        self.m().m_context_group_id = context_group_id;
        self.m().m_session_id = session_id;
        self.m().m_inspector = inspector;
        self.m_channel.construct_managed_channel(
            channel,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() }),
        );
        self.m().m_custom_object_formatter_enabled = false;
        self.m_dispatcher.construct(self.p().cast::<u8>().add(size_of::<V8InspectorSession>()).cast());
        self.m().m_state = parse_state(saved_state);
        self.m().m_runtime_agent =
            unique_ptr::<V8RuntimeAgentImpl, default_delete<V8RuntimeAgentImpl>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_debugger_agent =
            unique_ptr::<V8DebuggerAgentImpl, default_delete<V8DebuggerAgentImpl>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_heap_profiler_agent =
            unique_ptr::<V8HeapProfilerAgentImpl, default_delete<V8HeapProfilerAgentImpl>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_profiler_agent =
            unique_ptr::<V8ProfilerAgentImpl, default_delete<V8ProfilerAgentImpl>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_console_agent =
            unique_ptr::<V8ConsoleAgentImpl, default_delete<V8ConsoleAgentImpl>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_schema_agent =
            unique_ptr::<V8SchemaAgentImpl, default_delete<V8SchemaAgentImpl>>::from_ptrrtcvoid(Ptr::null());
        self.m().m_inspected_objects = VectorV8InspectorSessionInspectable::new();
        self.m().use_binary_protocol = false;
        self.m().m_client_trust_level = client_trust_level;
        self.m().m_weak_this = weak_ptr::<Self>::new();
        {
            rt::temp!(t, String16);
            self.m_state.get_boolean(
                {
                    t.p().construct_from_str(c"use_binary_protocol".p());
                    t.live()
                },
                self.use_binary_protocol.p(),
            );
        }
        {
            let p = rt::operator_new(size_of::<V8RuntimeAgentImpl>()).cast::<V8RuntimeAgentImpl>();
            let a = rt::base_after!(self.p(), V8InspectorSession, FrontendChannel);
            rt::object!(t = String16::construct_from_str(DOMAIN_NAME.p().cast()));
            p.construct(self.p(), a, self.agent_state(t), shared_ptr::new_move(debugger_barrier.p()));
            self.m_runtime_agent.reset::<(), (), (), ()>(p);
        }
        Dispatcher::wire(self.m_dispatcher.p(), self.m_runtime_agent.get().cast());
        {
            let p = rt::operator_new(size_of::<V8DebuggerAgentImpl>()).cast::<V8DebuggerAgentImpl>();
            let a = rt::base_after!(self.p(), V8InspectorSession, FrontendChannel);
            rt::object!(t = String16::construct_from_str(Debugger::DOMAIN_NAME.p().cast()));
            let a_2 = self.agent_state(t);
            rt::scoped!(vector<V8URLBreakpoint, allocator<V8URLBreakpoint>>, t_2 = vector::new_move(embedder_state.url_breakpoints.p()));
            p.construct(self.p(), a, a_2, t_2.p());
            self.m_debugger_agent.reset::<(), (), (), ()>(p);
        }
        Debugger::Dispatcher::wire(self.m_dispatcher.p(), self.m_debugger_agent.get().cast());
        {
            let p = rt::operator_new(size_of::<V8ConsoleAgentImpl>()).cast::<V8ConsoleAgentImpl>();
            let a = rt::base_after!(self.p(), V8InspectorSession, FrontendChannel);
            rt::object!(t = String16::construct_from_str(Console::DOMAIN_NAME.p().cast()));
            p.construct(self.p(), a, self.agent_state(t));
            self.m_console_agent.reset::<(), (), (), ()>(p);
        }
        Console::Dispatcher::wire(self.m_dispatcher.p(), self.m_console_agent.get().cast());
        if matches!(self.m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            {
                let p = rt::operator_new(size_of::<V8ProfilerAgentImpl>()).cast::<V8ProfilerAgentImpl>();
                let a = rt::base_after!(self.p(), V8InspectorSession, FrontendChannel);
                rt::object!(t = String16::construct_from_str(Profiler::DOMAIN_NAME.p().cast()));
                p.construct(self.p(), a, self.agent_state(t));
                self.m_profiler_agent.reset::<(), (), (), ()>(p);
            }
            Profiler::Dispatcher::wire(self.m_dispatcher.p(), self.m_profiler_agent.get().cast());
            {
                let p = rt::operator_new(size_of::<V8HeapProfilerAgentImpl>()).cast::<V8HeapProfilerAgentImpl>();
                let a = rt::base_after!(self.p(), V8InspectorSession, FrontendChannel);
                rt::object!(t = String16::construct_from_str(HeapProfiler::DOMAIN_NAME.p().cast()));
                p.construct(self.p(), a, self.agent_state(t));
                self.m_heap_profiler_agent.reset::<(), (), (), ()>(p);
            }
            HeapProfiler::Dispatcher::wire(self.m_dispatcher.p(), self.m_heap_profiler_agent.get().cast());
            {
                let p = rt::operator_new(size_of::<V8SchemaAgentImpl>()).cast::<V8SchemaAgentImpl>();
                let a = rt::base_after!(self.p(), V8InspectorSession, FrontendChannel);
                rt::object!(t = String16::construct_from_str(Schema::DOMAIN_NAME.p().cast()));
                p.construct(self.p(), a, self.agent_state(t));
                self.m_schema_agent.reset::<(), (), (), ()>(p);
            }
            Schema::Dispatcher::wire(self.m_dispatcher.p(), self.m_schema_agent.get().cast());
        }
    }

    pub unsafe fn restore(&self, saved_state: StringView) {
        if saved_state.length() != 0 {
            self.m_runtime_agent.restore();
            self.m_debugger_agent.restore();
            if self.m_heap_profiler_agent.to_bool() {
                self.m_heap_profiler_agent.restore();
            }
            if self.m_profiler_agent.to_bool() {
                self.m_profiler_agent.restore();
            }
            self.m_console_agent.restore();
        }
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE));
        self.m().base_frontend_channel.vptr = Ptr::new(rt::table!(V8_INSPECTOR_SESSION_IMPL_VTABLE, 1));
        {
            let _scope = rt::scoped(IsolateScope::new(self.m_inspector.isolate()));
            self.discard_injected_scripts();
            {
                rt::temp!(t, DispatchResponse);
                self.m_console_agent.disable(t.p());
                t.live();
            }
            if self.m_profiler_agent.to_bool() {
                rt::temp!(t, DispatchResponse);
                self.m_profiler_agent.disable(t.p());
                t.live();
            }
            if self.m_heap_profiler_agent.to_bool() {
                rt::temp!(t, DispatchResponse);
                self.m_heap_profiler_agent.disable(t.p());
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                self.m_debugger_agent.disable(t.p());
                t.live();
            }
            {
                rt::temp!(t, DispatchResponse);
                self.m_runtime_agent.disable(t.p());
                t.live();
            }
            self.m_inspector.disconnect(self.p());
        }
        self.m_weak_this.destroy();
        self.m_inspected_objects.destroy_2();
        self.m_schema_agent.destroy::<(), (), (), ()>();
        self.m_console_agent.destroy::<(), (), (), ()>();
        self.m_profiler_agent.destroy::<(), (), (), ()>();
        self.m_heap_profiler_agent.destroy::<(), (), (), ()>();
        self.m_debugger_agent.destroy::<(), (), (), ()>();
        self.m_runtime_agent.destroy::<(), (), (), ()>();
        self.m_state.destroy::<(), (), (), ()>();
        self.m_dispatcher.destroy();
        self.m_channel.destroy();
        rt::base_after!(self.p(), V8InspectorSession, FrontendChannel).destroy();
        V8InspectorSession::destroy(self);
    }

    pub unsafe fn agent_state(&self, name: Ptr<String16>) -> Ptr<DictionaryValue> {
        let mut state = self.m_state.get_object(name);
        if state.is_null() {
            rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, new_state = DictionaryValue::create());
            state = new_state.get();
            self.m_state.set_object(name, unique_ptr::new_move(new_state.p()));
        }
        state
    }

    pub unsafe fn serialize_for_frontend(
        &self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
        let _message = rt::guard(message.p());
        rt::object!(vector<u8, allocator<u8>>, cbor = message.serialize());
        // DCHECK(check_cbor_message(span_from(cbor)).ok());
        if self.use_binary_protocol {
            return string_buffer_from_u8(Ptr::to(&mut rt::scoped(vector::new_move(cbor)).0));
        }
        rt::scoped!(vector<u8, allocator<u8>>, json = vector::<u8, allocator<u8>>::new());
        check!(
            convert_cbor_to_json(span_from_vector(cbor), json.p()).ok(),
            c"ConvertCBORToJSON(SpanFrom(cbor), &json).ok()"
        );
        string_buffer_from_u8(Ptr::to(&mut rt::scoped(vector::new_move(json.p())).0))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// protocol::FrontendChannel implementation.
    pub unsafe fn send_protocol_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(message.p());
        self.m_channel.send_response(call_id, self.serialize_for_frontend(unique_ptr::new_move(message.p())));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn send_protocol_notification(
        &self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(message.p());
        self.m_channel.send_notification(self.serialize_for_frontend(unique_ptr::new_move(message.p())));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn flush_protocol_notifications(&self) { self.m_channel.flush_protocol_notifications(); }

    pub unsafe fn reset(&self) {
        self.m_debugger_agent.arrow().reset();
        self.m_runtime_agent.arrow().reset();
        self.discard_injected_scripts();
    }

    pub unsafe fn discard_injected_scripts(&self) {
        self.m_inspected_objects.clear_2();
        let session_id = self.m_session_id;
        self.m_inspector.for_each_context(
            self.m_context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                    move |context: Ptr<InspectedContext>| {
                        context.discard_injected_script(session_id);
                    }
                ))
                .0,
            ),
        );
        self.m_inspector.promise_handler_tracker().make_weak_for_session(session_id);
    }

    pub unsafe fn find_injected_script(
        &self,
        ret: Ptr<DispatchResponse>,
        context_id: i32,
        injected_script: Ptr<shared_ptr<InjectedScript>>,
        inspected_context: Ptr<shared_ptr<InspectedContext>>,
    ) {
        injected_script
            .assign_move(Ptr::to(&mut rt::scoped(<shared_ptr<InjectedScript>>::from_ptrrtcvoid(Ptr::null())).0));
        rt::scoped!(
            shared_ptr<InspectedContext>,
            context = self.m_inspector.get_context_with_context_id(self.m_context_group_id, context_id)
        );
        if !context.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot find context with specified id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        injected_script.assign_move(Ptr::to(&mut rt::scoped(context.get_injected_script(self.m_session_id)).0));
        if !injected_script.to_bool() {
            injected_script.assign_move(Ptr::to(&mut rt::scoped(context.create_injected_script(self.m_session_id)).0));
            if self.m_custom_object_formatter_enabled {
                injected_script.set_custom_object_formatter_enabled(true);
            }
        }
        if !inspected_context.is_null() {
            inspected_context.assign(context);
        }
        DispatchResponse::success(ret);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn isolate_id(&self) -> usize {
        if matches!(self.m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            self.m_inspector.isolate_id()
        } else {
            0
        }
    }

    pub unsafe fn find_injected_script_remote_object_id_base(
        &self,
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<RemoteObjectIdBase>,
        injected_script: Ptr<shared_ptr<InjectedScript>>,
        inspected_context: Ptr<shared_ptr<InspectedContext>>,
    ) {
        if object_id.isolate_id() != self.isolate_id() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Cannot find context with specified id".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        self.find_injected_script(ret, object_id.context_id(), injected_script, inspected_context);
    }

    pub unsafe fn release_object_group(&self, object_group: StringView) {
        rt::object!(String16, t = to_string16(object_group.p()));
        self.release_object_group_string16(t);
    }

    pub unsafe fn release_object_group_string16(&self, object_group: Ptr<String16>) {
        let session_id = self.m_session_id;
        self.m_inspector.for_each_context(
            self.m_context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                    move |context: Ptr<InspectedContext>| {
                        rt::scoped!(
                            shared_ptr<InjectedScript>,
                            injected_script = context.get_injected_script(session_id)
                        );
                        if injected_script.to_bool() {
                            injected_script.release_object_group(object_group);
                        }
                    }
                ))
                .0,
            ),
        );
        if !object_group.is_empty() {
            self.m_inspector.promise_handler_tracker().make_weak_for_object_group(self.m_session_id, object_group);
        }
    }

    pub unsafe fn unwrap_object_string_buffer(
        &self,
        error: Ptr<unique_ptr<StringBuffer, default_delete<StringBuffer>>>,
        object_id: StringView,
        object: Ptr<Local<Value>>,
        context: Ptr<Local<Context>>,
        object_group: Ptr<unique_ptr<StringBuffer, default_delete<StringBuffer>>>,
    ) -> bool {
        rt::scoped!(String16, object_group_string = String16::new());
        rt::local!(response, DispatchResponse);
        {
            rt::object!(String16, t = to_string16(object_id.p()));
            self.unwrap_object(
                response,
                t,
                object,
                context,
                if !object_group.is_null() { object_group_string.p() } else { Ptr::null() },
            );
        }
        let _response = rt::guard(response);
        if response.is_error() {
            if !error.is_null() {
                let msg = response.message();
                rt::object!(t = String16::from_utf8(msg.data(), msg.size()));
                rt::scoped!(unique_ptr<StringBuffer, default_delete<StringBuffer>>, t_2 = string_buffer_from(t));
                error.assign_move::<(), (), ()>(t_2.p());
            }
            return false;
        }
        if !object_group.is_null() {
            object_group.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(string_buffer_from(Ptr::to(
                    &mut rt::scoped(String16::new_move(object_group_string.p())).0,
                )))
                .0,
            ));
        }
        true
    }

    pub unsafe fn unwrap_object(
        &self,
        ret: Ptr<DispatchResponse>,
        object_id: Ptr<String16>,
        object: Ptr<Local<Value>>,
        context: Ptr<Local<Context>>,
        object_group: Ptr<String16>,
    ) {
        rt::scoped!(unique_ptr<RemoteObjectId, default_delete<RemoteObjectId>>, remote_id = unique_ptr::<RemoteObjectId, default_delete<RemoteObjectId>>::new());
        rt::object!(DispatchResponse, response = RemoteObjectId::parse(object_id, remote_id.p()));
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = self.find_injected_script_remote_object_id_base(
                    remote_id.get().cast(),
                    injected_script.p(),
                    inspected_context.p()
                )
            );
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        {
            rt::object!(DispatchResponse, t = injected_script.find_object(remote_id.deref(), object));
            response.assign_move(t);
        }
        if !response.is_success() {
            *ret.m() = DispatchResponse::new_move(response);
            return;
        }
        *context.m() = injected_script.context().context();
        if !object_group.is_null() {
            rt::object!(String16, t = injected_script.object_group_name(remote_id.deref()));
            object_group.assign_move(t);
        }
        DispatchResponse::success(ret);
    }

    pub unsafe fn wrap_object(
        &self,
        context: Local<Context>,
        value: Local<Value>,
        group_name: StringView,
        generate_preview: bool,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        rt::object!(String16, t = to_string16(group_name.p()));
        rt::scoped!(unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>, t_2 = self.wrap_object_string16(context, value, t, generate_preview));
        unique_ptr::from_unique_ptr_2::<_, ProtocolObject<Runtime::RemoteObject>>(t_2.p())
    }

    pub unsafe fn wrap_object_string16(
        &self,
        context: Local<Context>,
        value: Local<Value>,
        group_name: Ptr<String16>,
        generate_preview: bool,
    ) -> unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>> {
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = self.find_injected_script(
                    InspectedContext::context_id_with_context(context),
                    injected_script.p(),
                    inspected_context.p()
                )
            );
        }
        if !injected_script.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>, result = unique_ptr::<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>>::new());
        rt::local!(response, DispatchResponse);
        {
            rt::temp!(t, WrapOptions);
            rt::temp!(t_3, WrapOptions);
            rt::temp!(t_2, WrapOptions);
            injected_script.wrap_object(
                response,
                value,
                group_name,
                {
                    if generate_preview {
                        *t.p().m() = WrapOptions {
                            mode: WrapMode::Preview,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new(),
                            },
                        };
                        t_2.p().construct_move(t.live());
                    } else {
                        *t_3.p().m() = WrapOptions {
                            mode: WrapMode::IdOnly,
                            serialization_options: WrapSerializationOptions {
                                max_depth: MAX_INT,
                                additional_parameters: Global::new(),
                            },
                        };
                        t_2.p().construct_move(t_3.live());
                    }
                    t_2.live()
                },
                result.p(),
            );
        }
        let _response = rt::guard(response);
        // Wrapping can fail after the remote object was partially built, e.g. when a
        // custom formatter terminated execution. Don't return the partial result in
        // that case, so that callers don't continue to call into V8.
        if !response.is_success() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(result.p())
    }

    pub unsafe fn wrap_table(
        &self,
        context: Local<Context>,
        table: Local<Object>,
        columns: MaybeLocal<Array>,
    ) -> unique_ptr<Runtime::RemoteObject, default_delete<Runtime::RemoteObject>> {
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = <shared_ptr<InjectedScript>>::new());
        rt::scoped!(shared_ptr<InspectedContext>, inspected_context = <shared_ptr<InspectedContext>>::new());
        {
            rt::object!(
                DispatchResponse,
                t = self.find_injected_script(
                    InspectedContext::context_id_with_context(context),
                    injected_script.p(),
                    inspected_context.p()
                )
            );
        }
        if !injected_script.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        injected_script.wrap_table(table, columns)
    }

    pub unsafe fn set_custom_object_formatter_enabled(&self, enabled: bool) {
        self.m().m_custom_object_formatter_enabled = enabled;
        let session_id = self.m_session_id;
        self.m_inspector.for_each_context(
            self.m_context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                    move |context: Ptr<InspectedContext>| {
                        rt::scoped!(
                            shared_ptr<InjectedScript>,
                            injected_script = context.get_injected_script(session_id)
                        );
                        if injected_script.to_bool() {
                            injected_script.set_custom_object_formatter_enabled(enabled);
                        }
                    }
                ))
                .0,
            ),
        );
    }

    pub unsafe fn report_all_contexts(&self, agent: Ptr<V8RuntimeAgentImpl>) {
        self.m_inspector.for_each_context(
            self.m_context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut InspectedContext>>(rt::function!(
                    move |context: Ptr<InspectedContext>| {
                        agent.report_execution_context_created(context);
                    }
                ))
                .0,
            ),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// V8InspectorSession implementation.
    pub unsafe fn dispatch_protocol_message(&self, message: StringView, associated_data: StringView) {
        rt::object!(allow_script = AllowJavascriptExecutionScope::construct(self.m_inspector.isolate()));
        let _keep_alive = rt::scoped(KeepSessionAliveScope::new(self.p()));
        rt::scoped!(vector<u8, allocator<u8>>, converted_cbor = vector::<u8, allocator<u8>>::new());
        let cbor: span<u8> = if is_cbor_message(message) {
            self.m().use_binary_protocol = true;
            {
                rt::temp!(t, String16);
                self.m_state.set_boolean(
                    {
                        t.p().construct_from_str(c"use_binary_protocol".p());
                        t.live()
                    },
                    true,
                );
            }
            span::with_first(message.characters8(), message.length())
        } else {
            // We're ignoring the return value of the conversion function
            // intentionally. It means the |parsed_message| below will be nullptr.
            let status = convert_to_cbor(message, converted_cbor.p());
            if !status.ok() {
                {
                    let a = self.m_channel.arrow();
                    rt::object!(string, t = status.to_ascii_string());
                    rt::object!(t_2 = DispatchResponse::parse_error(t));
                    a.send_notification(self.serialize_for_frontend(create_error_notification(t_2)));
                }
                return;
            }
            span_from_vector(converted_cbor.p())
        };
        rt::scoped!(string, associated_data_copy = string::new());
        let associated_data_view: string_view = if associated_data.is8_bit() {
            string_view::with_value(associated_data.characters8().cast(), associated_data.length())
        } else {
            {
                rt::object!(String16, t = to_string16(associated_data.p()));
                rt::object!(string, t_2 = t.utf8());
                associated_data_copy.assign_move(t_2);
            }
            associated_data_copy.to_basic_string_view()
        };
        rt::object!(
            dispatchable =
                Dispatchable::construct(cbor, associated_data_view, Ptr::to(&mut rt::scoped(function_28::new()).0))
        );
        if !dispatchable.ok() {
            if !dispatchable.has_call_id() {
                let a = self.m_channel.arrow();
                rt::object!(DispatchResponse, t = dispatchable.dispatch_error());
                a.send_notification(self.serialize_for_frontend(create_error_notification(t)));
            } else {
                rt::temp!(t, DispatchResponse);
                self.m_channel.send_response(
                    dispatchable.call_id(),
                    self.serialize_for_frontend(create_error_response(dispatchable.call_id(), {
                        dispatchable.dispatch_error(t.p());
                        t.live()
                    })),
                );
            }
            return;
        }
        self.m_dispatcher.dispatch(dispatchable);
    }

    pub unsafe fn state(&self, ret: Ptr<vector<u8, allocator<u8>>>) { self.m_state.serialize(ret); }

    pub unsafe fn supported_domains(&self, ret: Ptr<VectorDomain>) {
        rt::object!(VectorDomain_2, domains = self.supported_domains_impl());
        *ret.m() = VectorDomain::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < domains.size() {
            ret.push_back(Ptr::to(
                &mut rt::scoped(unique_ptr::<Domain, default_delete<Domain>>::from_unique_ptr_2::<
                    _,
                    ProtocolObject<Schema::Domain>,
                >(domains.index_mut(i)))
                .0,
            ));
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn supported_domains_impl(&self, ret: Ptr<VectorDomain_2>) {
        *ret.m() = VectorDomain_2::new();
        let _result = rt::guard(ret);
        {
            rt::scoped!(DomainBuilder<0>, t = Schema::Domain::create());
            rt::temp!(t_3, String16);
            rt::temp!(t_2, String16);
            rt::scoped!(unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, t_4 = t.set_name({
                t_3.p().construct_from_str(DOMAIN_NAME.p().cast());
                t_3.live()
            }).set_version({
                t_2.p().construct_from_str(METAINFO_VERSION.p().cast());
                t_2.live()
            }).build());
            ret.push_back(t_4.p());
        }
        {
            rt::scoped!(DomainBuilder<0>, t = Schema::Domain::create());
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::scoped!(unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, t_4 = t.set_name({
                t_2.p().construct_from_str(Debugger::DOMAIN_NAME.p().cast());
                t_2.live()
            }).set_version({
                t_3.p().construct_from_str(Debugger::METAINFO_VERSION.p().cast());
                t_3.live()
            }).build());
            ret.push_back(t_4.p());
        }
        if matches!(self.m_client_trust_level, ClientTrustLevel::FullyTrusted) {
            {
                rt::scoped!(DomainBuilder<0>, t = Schema::Domain::create());
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::scoped!(unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, t_4 = t.set_name({
                    t_2.p().construct_from_str(Profiler::DOMAIN_NAME.p().cast());
                    t_2.live()
                }).set_version({
                    t_3.p().construct_from_str(Profiler::METAINFO_VERSION.p().cast());
                    t_3.live()
                }).build());
                ret.push_back(t_4.p());
            }
            {
                rt::scoped!(DomainBuilder<0>, t = Schema::Domain::create());
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::scoped!(unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, t_4 = t.set_name({
                    t_2.p().construct_from_str(HeapProfiler::DOMAIN_NAME.p().cast());
                    t_2.live()
                }).set_version({
                    t_3.p().construct_from_str(HeapProfiler::METAINFO_VERSION.p().cast());
                    t_3.live()
                }).build());
                ret.push_back(t_4.p());
            }
            rt::scoped!(DomainBuilder<0>, t = Schema::Domain::create());
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::scoped!(unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, t_4 = t.set_name({
                t_2.p().construct_from_str(Schema::DOMAIN_NAME.p().cast());
                t_2.live()
            }).set_version({
                t_3.p().construct_from_str(Schema::METAINFO_VERSION.p().cast());
                t_3.live()
            }).build());
            ret.push_back(t_4.p());
        }
        core::mem::forget(_result);
    }

    pub unsafe fn add_inspected_object(
        &self,
        mut inspectable: unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
    ) {
        let _inspectable = rt::guard(inspectable.p());
        self.m_inspected_objects.insert(__wrap_iter::from_ptr(self.m_inspected_objects.begin_mut()), inspectable.p());
        if self.m_inspected_objects.size() > Self::INSPECTED_OBJECT_BUFFER_SIZE as usize {
            self.m_inspected_objects.resize_usize(Self::INSPECTED_OBJECT_BUFFER_SIZE as usize);
        }
    }

    pub unsafe fn inspected_object(&self, num: u32) -> Ptr<V8InspectorSessionInspectable> {
        if num as usize >= self.m_inspected_objects.size() {
            return Ptr::null();
        }
        self.m_inspected_objects.index_mut(num as usize).get()
    }

    pub unsafe fn schedule_pause_on_next_statement(&self, break_reason: StringView, break_details: StringView) {
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        convert_to_cbor(break_details, cbor.p());
        rt::temp!(t, String16);
        self.m_debugger_agent.schedule_pause_on_next_statement(
            {
                to_string16(t.p(), break_reason.p());
                t.live()
            },
            DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(cbor.data_mut(), cbor.size())),
        );
    }

    pub unsafe fn cancel_pause_on_next_statement(&self) { self.m_debugger_agent.cancel_pause_on_next_statement(); }

    pub unsafe fn break_program(&self, break_reason: StringView, break_details: StringView) {
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        convert_to_cbor(break_details, cbor.p());
        rt::temp!(t, String16);
        self.m_debugger_agent.break_program(
            {
                to_string16(t.p(), break_reason.p());
                t.live()
            },
            DictionaryValue::cast_unique_ptr(Protocol::Value::parse_binary(cbor.data_mut(), cbor.size())),
        );
    }

    pub unsafe fn set_skip_all_pauses(&self, skip: bool) {
        rt::temp!(t, DispatchResponse);
        self.m_debugger_agent.set_skip_all_pauses(t.p(), skip);
        t.live();
    }

    pub unsafe fn set_skip_all_pauses_for_internal_use(&self, skip: bool) {
        self.m_debugger_agent.set_skip_all_pauses_for_internal_use(skip);
    }

    pub unsafe fn resume(&self, terminate_on_resume: bool) {
        rt::temp!(t, DispatchResponse);
        self.m_debugger_agent.resume(t.p(), optional_2::from_value_2(terminate_on_resume));
        t.live();
    }

    pub unsafe fn step_over(&self) {
        rt::temp!(t, DispatchResponse);
        self.m_debugger_agent.step_over(t.p(), unique_ptr::new(), unique_ptr::new());
        t.live();
    }

    pub unsafe fn search_in_text_by_lines(
        &self,
        ret: Ptr<VectorSearchMatch>,
        text: StringView,
        query: StringView,
        case_sensitive: bool,
        is_regex: bool,
    ) {
        // TODO(dgozman): search may operate on StringView and avoid copying |text|.
        rt::local!(matches, VectorSearchMatch_2);
        {
            let m_inspector = self.m_inspector;
            rt::object!(String16, t = to_string16(text.p()));
            rt::object!(String16, t_2 = to_string16(query.p()));
            search_in_text_by_lines_impl(matches, m_inspector, t, t_2, case_sensitive, is_regex);
        }
        let _matches = rt::guard(matches);
        *ret.m() = VectorSearchMatch::new();
        let _result = rt::guard(ret);
        let mut i: usize = 0;
        while i < matches.size() {
            ret.push_back(Ptr::to(
                &mut rt::scoped(unique_ptr::<SearchMatch, default_delete<SearchMatch>>::from_unique_ptr_search_match(
                    matches.index_mut(i),
                ))
                .0,
            ));
            i += 1;
        }
        core::mem::forget(_result);
    }

    pub unsafe fn trigger_precise_coverage_delta_update(&self, occasion: StringView) {
        if self.m_profiler_agent.to_bool() {
            rt::temp!(t, String16);
            self.m_profiler_agent.trigger_precise_coverage_delta_update({
                to_string16(t.p(), occasion.p());
                t.live()
            });
        }
    }

    pub unsafe fn evaluate(
        &self,
        context: Local<Context>,
        expression: StringView,
        include_command_line_api: bool,
    ) -> EvaluateResult {
        rt::object!(handle_scope = EscapableHandleScope::construct(self.m_inspector.isolate()));
        rt::object!(
            scope = InjectedScriptContextScope::construct(self.p(), InspectedContext::context_id_with_context(context))
        );
        if {
            rt::object!(DispatchResponse, t = scope.initialize());
            !t.is_success()
        } {
            return EvaluateResult { type_: EvaluateResultResultType::NotRun, value: Local::new() };
        }
        // Temporarily allow eval.
        scope.allow_code_generation_from_strings();
        scope.set_try_catch_verbose();
        if include_command_line_api {
            scope.install_command_line_api();
        }
        let maybe_result_value: MaybeLocal<Value> = {
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(scope.context(), MicrotasksScopeType::RunMicrotasks)
            );
            let source = to_v8_string_string_view(self.m_inspector.isolate(), expression.p());
            evaluate_global(
                self.m_inspector.isolate(),
                source,
                EvaluateGlobalMode::Default,
                /* repl_mode= */ false,
            )
        };
        if scope.try_catch().has_caught() {
            return EvaluateResult {
                type_: EvaluateResultResultType::Exception,
                value: handle_scope.escape(scope.try_catch().exception()),
            };
        }
        let mut result = Local::<Value>::new();
        check!(maybe_result_value.to_local(result.p()), c"maybeResultValue.ToLocal(&result)");
        EvaluateResult { type_: EvaluateResultResultType::Success, value: handle_scope.escape(result) }
    }

    pub unsafe fn stop(&self) { self.m_debugger_agent.stop(); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_inspector_session_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
